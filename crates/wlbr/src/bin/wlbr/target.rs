mod sources;

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use wlbr::target::sites::Site;
use wlbr::target::{NameUsage, TargetLists, TextReport, build_target_lists, count_names};
use wlbr::terms::to_file_content;

use crate::messages::{describe_opening, describe_searching};
use crate::target::sources::{LeftOut, describe_source, visit_sources};

const REPOSITORY_MARK: [&str; 3] = ["crates", "wlbr", "Cargo.toml"];
const PARAMETERS_SUFFIX: &str = "-parameters";
const MOST_PERSONAL_DATA_LINES: usize = 100;
const MOST_TOKEN_LINES: usize = 10;
const MOST_CREDENTIAL_LINES: usize = 10;
const MOST_FILES_WITHOUT_A_URL: usize = 10;

struct TargetFiles {
    paths: PathBuf,
    parameters: PathBuf,
}

struct SourceReport {
    path: Option<PathBuf>,
    found: TextReport,
}

pub fn run_target(
    urls: &[PathBuf],
    hosts: &[String],
    limit: Option<NonZeroUsize>,
    output: &Path,
) -> Result<()> {
    eprintln!("{}", create_target_lists(urls, hosts, limit, output)?);
    Ok(())
}

fn create_target_lists(
    urls: &[PathBuf],
    hosts: &[String],
    limit: Option<NonZeroUsize>,
    output: &Path,
) -> Result<String> {
    let files = choose_files(output)?;
    let sites = parse_sites(hosts)?;
    let mut usage = NameUsage::default();
    let mut reports = Vec::new();
    let left_out = visit_sources(urls, |source| {
        reports.push(SourceReport {
            found: count_names(&source.text, source.lone_word, &sites, &mut usage),
            path: source.path,
        });
    })?;
    let reading = describe_reading_of(&reports, &left_out, &sites);
    let lists = build_target_lists(usage, limit);
    if lists.paths.is_empty() && lists.parameters.is_empty() {
        bail!("nenhum nome aproveitável; {reading}");
    }
    write_new_file(&files.paths, &lists.paths)?;
    write_new_file(&files.parameters, &lists.parameters)?;
    Ok(format!("{}\n{reading}", describe_lists(&files, &lists)))
}

fn parse_sites(hosts: &[String]) -> Result<Vec<Site>> {
    hosts
        .iter()
        .map(|host| {
            Site::parse(host).with_context(|| {
                format!("{host:?} não é um site; passe só o domínio ou o IP, como loja.exemplo")
            })
        })
        .collect()
}

fn describe_lists(files: &TargetFiles, lists: &TargetLists) -> String {
    let mut report = Vec::new();
    for (path, terms) in [
        (&files.paths, &lists.paths),
        (&files.parameters, &lists.parameters),
    ] {
        if !terms.is_empty() {
            report.push(format!(
                "escrito {} ({} linhas)",
                path.display(),
                terms.len()
            ));
        }
    }
    if lists.names_over_the_limit > 0 {
        report.push(format!(
            "{} nomes ficaram de fora pelo --max",
            lists.names_over_the_limit
        ));
    }
    report.join("\n")
}

fn describe_reading_of(reports: &[SourceReport], left_out: &LeftOut, sites: &[Site]) -> String {
    let total = |count: fn(&TextReport) -> usize| -> usize {
        reports.iter().map(|report| count(&report.found)).sum()
    };
    let mut description = vec![format!(
        "{} URLs lidas, {} linhas sem URL",
        total(|found| found.urls),
        total(|found| found.lines_without_a_url)
    )];
    if !sites.is_empty() {
        description.push(format!(
            "{} URLs de outros sites ficaram fora da lista, e {} caminhos sem o site entraram",
            total(|found| found.urls_of_other_sites),
            total(|found| found.paths_without_a_site)
        ));
    }
    description.extend(describe_files(reports));
    if !left_out.not_text.is_empty() {
        let kinds: Vec<String> = left_out
            .not_text
            .iter()
            .map(|(extension, count)| format!("{count} {extension}"))
            .collect();
        description.push(format!("pulados por não serem texto: {}", kinds.join(", ")));
    }
    if !left_out.unread.is_empty() {
        description.push(format!("não lidos:\n  {}", left_out.unread.join("\n  ")));
    }
    description.extend(describe_lines(
        "documento, e-mail, conta, senha ou chave privada",
        reports,
        |found| &found.lines_with_personal_data,
        MOST_PERSONAL_DATA_LINES,
    ));
    description.extend(describe_lines(
        "cara de token longo ou telefone",
        reports,
        |found| &found.lines_with_token_or_phone,
        MOST_TOKEN_LINES,
    ));
    description.extend(describe_lines(
        "cara de credencial, com um pedaço fora da lista",
        reports,
        |found| &found.lines_like_a_credential,
        MOST_CREDENTIAL_LINES,
    ));
    description.join("\n")
}

fn describe_files(reports: &[SourceReport]) -> Option<String> {
    let files = reports
        .iter()
        .filter(|report| report.path.is_some())
        .count();
    let without_a_url: Vec<String> = reports
        .iter()
        .filter(|report| report.found.urls == 0)
        .filter_map(|report| report.path.as_deref().map(describe_source))
        .collect();
    if files == 0 {
        None
    } else if without_a_url.is_empty() {
        Some(format!("{files} arquivos lidos"))
    } else {
        Some(format!(
            "{files} arquivos lidos, {} sem nenhuma URL: {}",
            without_a_url.len(),
            first_of(&without_a_url, MOST_FILES_WITHOUT_A_URL)
        ))
    }
}

fn describe_lines(
    finding: &str,
    reports: &[SourceReport],
    lines_of: fn(&TextReport) -> &[usize],
    most_in_a_file: usize,
) -> Option<String> {
    let mut total = 0;
    let mut places = String::new();
    for report in reports {
        let lines = lines_of(&report.found);
        if lines.is_empty() {
            continue;
        }
        total += lines.len();
        if let Some(path) = &report.path {
            places.push_str("\n  ");
            places.push_str(&describe_source(path));
            places.push(':');
        }
        places.push(' ');
        places.push_str(&first_of(lines, most_in_a_file));
    }
    (total > 0).then(|| format!("{total} linhas com {finding}:{places}"))
}

fn first_of(items: &[impl ToString], limit: usize) -> String {
    let shown: Vec<String> = items.iter().take(limit).map(ToString::to_string).collect();
    let rest = if items.len() > limit { "..." } else { "" };
    format!("{}{rest}", shown.join(", "))
}

fn choose_files(output: &Path) -> Result<TargetFiles> {
    let (Some(stem), Some(folder)) = (output.file_stem(), output.parent()) else {
        bail!("{} não é um nome de arquivo", output.display());
    };
    let folder = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    let real_folder = folder
        .canonicalize()
        .with_context(|| describe_opening(folder))?;
    if is_inside_the_repository(&real_folder)? {
        bail!(
            "a lista tem nomes do alvo e não pode ficar dentro do repositório das listas, que é \
             público; escolha uma pasta fora dele"
        );
    }
    let mut parameters_name = stem.to_owned();
    parameters_name.push(PARAMETERS_SUFFIX);
    if let Some(extension) = output.extension() {
        parameters_name.push(".");
        parameters_name.push(extension);
    }
    let files = TargetFiles {
        paths: output.to_owned(),
        parameters: output.with_file_name(parameters_name),
    };
    refuse_existing(&files.paths)?;
    refuse_existing(&files.parameters)?;
    Ok(files)
}

fn is_inside_the_repository(folder: &Path) -> Result<bool> {
    for ancestor in folder.ancestors() {
        if has_the_repository_mark(ancestor)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_the_repository_mark(folder: &Path) -> Result<bool> {
    let marked_file: PathBuf = folder.join(REPOSITORY_MARK.iter().collect::<PathBuf>());
    marked_file
        .try_exists()
        .with_context(|| describe_searching(&marked_file))
}

fn refuse_existing(file: &Path) -> Result<()> {
    if exists(file)? {
        bail!("{} já existe; escolha outro nome", file.display());
    }
    Ok(())
}

fn exists(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| describe_searching(path)),
    }
}

fn write_new_file(path: &Path, terms: &[String]) -> Result<()> {
    if terms.is_empty() {
        return Ok(());
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(to_file_content(terms).as_bytes()))
        .with_context(|| format!("escrevendo {}", path.display()))
}
