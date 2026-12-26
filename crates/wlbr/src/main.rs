use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use wlbr::combine::{COMBINED_LIST, is_in_sync, write_combined};
use wlbr::diff::{compare, read_terms_in_folder};
use wlbr::generate::{
    HandwrittenTerm, TOP_1K, TOP_10K, build_list, parse_handwritten, parse_terms, to_file_content,
};
use wlbr::target_files::create_target_lists;
use wlbr::url_terms::TermKind;
use wlbr::verify::find_problems_in_folders;

#[derive(Parser)]
#[command(
    name = "wlbr",
    version,
    about = "Wordlists em português do Brasil: geração, conferência e lista sob medida para um alvo"
)]
struct Cli {
    #[arg(
        long,
        global = true,
        default_value = ".",
        help = "Raiz do repositório das listas"
    )]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Gera as listas finais a partir de `sectors/` e `seeds/`")]
    Generate {
        #[arg(
            long,
            help = "Não escreve: falha se os arquivos commitados diferirem do que seria gerado"
        )]
        check: bool,
    },
    #[command(
        about = "Checagens de qualidade das listas (duplicadas, vazias, UTF-8, LF, dados pessoais)"
    )]
    Verify,
    #[command(
        about = "Junta a lista própria, o raft e o SecLists em combined/directories.txt (GPL-3.0 ou posterior)"
    )]
    Combine {
        #[arg(
            long,
            help = "Não escreve: falha se o arquivo commitado diferir do que seria gerado"
        )]
        check: bool,
    },
    #[command(
        about = "Monta listas sob medida para um teste autorizado, a partir das URLs do alvo (não usa a rede)"
    )]
    Target {
        #[arg(
            long,
            help = "Arquivo com uma URL por linha (sem ele, lê a entrada padrão)"
        )]
        urls: Option<PathBuf>,
        #[arg(
            long,
            help = "Arquivo novo para os caminhos; os parâmetros vão para outro, com `-parameters` no nome"
        )]
        output: PathBuf,
    },
    #[command(about = "Compara uma lista com o SecLists")]
    Diff {
        #[arg(long, help = "Pasta local do SecLists (commit fixado)")]
        seclists: PathBuf,
        #[arg(long, help = "Arquivo de lista a comparar")]
        list: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("erro: {error:#}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let root = cli.root;
    match cli.command {
        Command::Generate { check } => return run_generate(&root, check),
        Command::Verify => return run_verify(&root),
        Command::Combine { check } => return run_combine(&root, check),
        Command::Target { urls, output } => {
            eprintln!("{}", create_target_lists(urls.as_deref(), &output)?);
        }
        Command::Diff { seclists, list } => run_diff(&seclists, &list)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn read_handwritten_files(files: &[PathBuf]) -> Result<Vec<HandwrittenTerm>> {
    let mut terms = Vec::new();
    for file in files {
        terms.extend(parse_handwritten(
            &fs::read_to_string(file).with_context(|| format!("lendo {}", file.display()))?,
        ));
    }
    Ok(terms)
}

fn text_files_in(folder: &Path) -> Result<Vec<PathBuf>> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let mut files: Vec<_> = fs::read_dir(folder)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "txt"))
        .collect();
    files.sort();
    Ok(files)
}

fn build_generated_files(root: &Path) -> Result<Vec<(PathBuf, String)>> {
    let list_sources = [
        (
            TermKind::Path,
            text_files_in(&root.join("sectors"))?,
            "content",
            "directories",
        ),
        (
            TermKind::Parameter,
            text_files_in(&root.join("seeds"))?,
            "parameters",
            "parameters",
        ),
    ];
    let mut generated = Vec::new();
    for (kind, sources, folder, name) in list_sources {
        let list = build_list(&read_handwritten_files(&sources)?, kind);
        if list.is_empty() {
            continue;
        }
        let path_with = |suffix: &str| PathBuf::from(folder).join(format!("{name}{suffix}.txt"));
        generated.push((path_with(""), to_file_content(&list)));
        if list.len() > TOP_10K {
            generated.push((path_with("-top10k"), to_file_content(&list[..TOP_10K])));
        }
        if list.len() > TOP_1K {
            generated.push((path_with("-top1k"), to_file_content(&list[..TOP_1K])));
        }
    }
    Ok(generated)
}

fn run_generate(root: &Path, check: bool) -> Result<ExitCode> {
    let generated = build_generated_files(root)?;
    if check {
        let mut outdated = Vec::new();
        for (path, content) in &generated {
            if fs::read_to_string(root.join(path)).ok().as_deref() != Some(content.as_str()) {
                outdated.push(path.display().to_string());
            }
        }
        if outdated.is_empty() {
            eprintln!("listas geradas em sincronia");
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!(
            "fora de sincronia (rode `wlbr generate`): {}",
            outdated.join(", ")
        );
        return Ok(ExitCode::from(1));
    }
    for (path, content) in &generated {
        let target = root.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, content)?;
        eprintln!(
            "escrito {} ({} linhas)",
            path.display(),
            content.lines().count()
        );
    }
    if generated.is_empty() {
        eprintln!("nada a gerar: sectors/ e seeds/ não têm termos");
    }
    Ok(ExitCode::SUCCESS)
}

fn run_combine(root: &Path, check: bool) -> Result<ExitCode> {
    if !check {
        let (_, lines) = write_combined(root)?;
        eprintln!("escrito {COMBINED_LIST} ({lines} linhas)");
        return Ok(ExitCode::SUCCESS);
    }
    if is_in_sync(root)? {
        eprintln!("lista combinada em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("fora de sincronia (rode `wlbr combine`): {COMBINED_LIST}");
    Ok(ExitCode::from(1))
}

fn run_verify(root: &Path) -> Result<ExitCode> {
    let folders = [
        "sectors",
        "seeds",
        "content",
        "parameters",
        "api",
        "subdomains",
        "frameworks",
        "combined",
    ]
    .map(|folder| root.join(folder));
    let paths: Vec<&Path> = folders.iter().map(PathBuf::as_path).collect();
    let problems = find_problems_in_folders(&paths)?;
    if problems.is_empty() {
        eprintln!("listas ok");
        return Ok(ExitCode::SUCCESS);
    }
    for (file, problem) in &problems {
        eprintln!("{file}: {problem}");
    }
    eprintln!("{} problema(s) encontrado(s)", problems.len());
    Ok(ExitCode::from(1))
}

fn run_diff(seclists: &Path, list: &Path) -> Result<()> {
    let seclists_terms = read_terms_in_folder(seclists)?;
    let terms = parse_terms(
        &fs::read_to_string(list).with_context(|| format!("lendo {}", list.display()))?,
    );
    let comparison = compare(&terms, &seclists_terms);
    println!("| Lista | Termos | Já no `SecLists` | Novos | Sobreposição |");
    println!("| --- | --- | --- | --- | --- |");
    println!(
        "| `{}` | {} | {} | {} | {:.1}% |",
        list.display(),
        comparison.total,
        comparison.already_covered,
        comparison.new_terms.len(),
        comparison.overlap_percentage()
    );
    Ok(())
}
