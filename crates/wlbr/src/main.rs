use std::fmt::Write as _;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use wlbr::collect::{self, DEFAULT_CDX_URL, Options, Summary};
use wlbr::combine::{COMBINED_LIST, is_in_sync, write_combined};
use wlbr::config::{read_collection_config, read_domain_sample, read_stoplist};
use wlbr::diff::{compare, read_terms_in_folder};
use wlbr::generate::{
    HandwrittenTerm, TOP_1K, TOP_10K, build_list, parse_handwritten, parse_terms, to_file_content,
};
use wlbr::normalize::normalize_term;
use wlbr::pii::contains_personal_data;
use wlbr::rank::{RankedTerm, rank_terms};
use wlbr::record::Record;
use wlbr::target_files::create_target_lists;
use wlbr::url_terms::TermKind;
use wlbr::verify::find_problems_in_folders;

#[derive(Parser)]
#[command(
    name = "wlbr",
    version,
    about = "Wordlists em pt-BR: coleta, filtro, ranking e geração"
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
    #[command(
        about = "Coleta URLs arquivadas no Wayback Machine e grava só os termos (nunca URLs completas)"
    )]
    Collect {
        #[arg(long, help = "Coleta só este setor")]
        sector: Option<String>,
        #[arg(
            long,
            default_value = DEFAULT_CDX_URL,
            help = "Endereço do CDX (útil para testes)"
        )]
        base_url: String,
        #[arg(
            long,
            help = "Pausa entre requisições, em ms (padrão: `config/collection.toml`)"
        )]
        pause_ms: Option<u64>,
    },
    #[command(about = "Normaliza os termos coletados e aplica as regras de corte e a stoplist")]
    Normalize,
    #[command(about = "Conta a frequência dos termos e escreve `ranking/ranking.tsv`")]
    Rank,
    #[command(about = "Gera as listas finais a partir de `sectors/`, `seeds/` e do ranking")]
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
    #[command(about = "Roda o ffuf contra os alvos de teste. Ainda não implementado")]
    Benchmark,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("erro: {error:#}");
            ExitCode::from(1)
        }
    }
}

async fn run(cli: Cli) -> Result<ExitCode> {
    let root = cli.root;
    match cli.command {
        Command::Collect {
            sector,
            base_url,
            pause_ms,
        } => run_collect(&root, sector.as_deref(), base_url, pause_ms).await?,
        Command::Normalize => run_normalize(&root)?,
        Command::Rank => run_rank(&root)?,
        Command::Generate { check } => return run_generate(&root, check),
        Command::Verify => return run_verify(&root),
        Command::Combine { check } => return run_combine(&root, check),
        Command::Target { urls, output } => {
            eprintln!("{}", create_target_lists(urls.as_deref(), &output)?);
        }
        Command::Diff { seclists, list } => run_diff(&seclists, &list)?,
        Command::Benchmark => {
            eprintln!(
                "benchmark ainda não implementado: planejado para rodar o ffuf contra tests/targets/"
            );
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}

async fn run_collect(
    root: &Path,
    sector: Option<&str>,
    base_url: String,
    pause_ms: Option<u64>,
) -> Result<()> {
    let config = read_collection_config(&root.join("config/collection.toml"))?;
    let sample = read_domain_sample(&root.join("config/domains.toml"))?;
    let options = Options {
        base_url,
        pause: Duration::from_millis(pause_ms.unwrap_or(config.requests.pause_ms)),
        max_pages: config.requests.max_pages,
        max_attempts: config.requests.max_attempts,
    };
    let selected: Vec<_> = sample
        .sectors
        .iter()
        .filter(|candidate| sector.is_none_or(|name| name == candidate.name.as_str()))
        .collect();
    if selected.iter().all(|sector| sector.domains.is_empty()) {
        bail!(
            "nenhum domínio configurado em config/domains.toml; escolha a amostra antes de coletar"
        );
    }
    let output_folder = root.join("data/raw");
    fs::create_dir_all(&output_folder)?;
    let client = collect::create_client()?;
    let mut total = Summary::default();
    for sector in selected {
        if sector.domains.len() > sector.quota {
            bail!(
                "setor {} tem {} domínios, acima da cota de {}",
                sector.name,
                sector.domains.len(),
                sector.quota
            );
        }
        let mut file = BufWriter::new(fs::File::create(
            output_folder.join(format!("{}.tsv", sector.name)),
        )?);
        for domain in &sector.domains {
            eprintln!("coletando {domain} ({})", sector.name);
            let summary = collect::collect_domain(&client, &options, domain, &mut file).await?;
            total.add(summary);
        }
        file.flush()?;
    }
    eprintln!(
        "coleta concluída: {} URLs vistas, {} descartadas por dado pessoal, {} termos gravados",
        total.urls, total.dropped_for_personal_data, total.terms
    );
    Ok(())
}

fn read_records(folder: &Path) -> Result<Vec<Record>> {
    let mut files: Vec<_> = fs::read_dir(folder)
        .with_context(|| format!("lendo {} (rode `wlbr collect` antes)", folder.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "tsv"))
        .collect();
    files.sort();
    let mut records = Vec::new();
    for file in files {
        for (index, line) in fs::read_to_string(&file)?.lines().enumerate() {
            records.push(
                Record::from_line(line)
                    .with_context(|| format!("{}:{}", file.display(), index + 1))?,
            );
        }
    }
    Ok(records)
}

fn run_normalize(root: &Path) -> Result<()> {
    let config = read_collection_config(&root.join("config/collection.toml"))?;
    let stoplist = read_stoplist(&root.join("config/stoplist.txt"))?;
    let records = read_records(&root.join("data/raw"))?;
    let total = records.len();
    let mut output = String::new();
    let mut kept = 0usize;
    for record in records {
        if contains_personal_data(&record.term) {
            continue;
        }
        if let Some(term) = normalize_term(&record.term, &config.rules, &stoplist) {
            output.push_str(&Record { term, ..record }.to_line());
            output.push('\n');
            kept += 1;
        }
    }
    fs::create_dir_all(root.join("data"))?;
    fs::write(root.join("data/normalized.tsv"), output)?;
    eprintln!("normalização: {kept} de {total} registros mantidos");
    Ok(())
}

fn run_rank(root: &Path) -> Result<()> {
    let config = read_collection_config(&root.join("config/collection.toml"))?;
    let text = fs::read_to_string(root.join("data/normalized.tsv"))
        .context("lendo data/normalized.tsv (rode `wlbr normalize` antes)")?;
    let records = text
        .lines()
        .map(Record::from_line)
        .collect::<Result<Vec<_>>>()?;
    let ranking = rank_terms(&records, &config.rules);
    let mut output = String::new();
    for ranked in &ranking {
        writeln!(
            output,
            "{}\t{}\t{}\t{}",
            ranked.kind.name(),
            ranked.term,
            ranked.occurrences,
            ranked.domains
        )?;
    }
    fs::create_dir_all(root.join("ranking"))?;
    fs::write(root.join("ranking/ranking.tsv"), output)?;
    eprintln!("ranking: {} termos acima dos cortes", ranking.len());
    Ok(())
}

fn read_ranking(root: &Path) -> Result<Vec<RankedTerm>> {
    let path = root.join("ranking/ranking.tsv");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let mut ranking = Vec::new();
    for (index, line) in fs::read_to_string(&path)?.lines().enumerate() {
        let columns: Vec<_> = line.split('\t').collect();
        let [kind, term, occurrences, domains] = columns[..] else {
            bail!("{}:{}: formato inválido", path.display(), index + 1)
        };
        let kind = TermKind::from_name(kind)
            .with_context(|| format!("{}:{}: tipo inválido", path.display(), index + 1))?;
        ranking.push(RankedTerm {
            kind,
            term: term.to_owned(),
            occurrences: occurrences.parse()?,
            domains: domains.parse()?,
        });
    }
    Ok(ranking)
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
    let ranking = read_ranking(root)?;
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
        let list = build_list(&read_handwritten_files(&sources)?, &ranking, kind);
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
        eprintln!("nada a gerar: sectors/, seeds/ e ranking/ não têm termos");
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
