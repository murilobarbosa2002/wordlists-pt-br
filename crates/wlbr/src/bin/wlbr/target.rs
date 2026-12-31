mod sources;

use std::cmp::Reverse;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use wlbr::target::lost_paths::line_of_each_lost_path;
use wlbr::target::sites::Site;
use wlbr::target::{
    NameUsage, SensitiveData, TargetLists, TextReport, build_target_lists, count_names,
};
use wlbr::terms::to_file_content;

use crate::messages::{describe_opening, describe_searching};
use crate::target::sources::{LeftOut, describe_source, visit_sources};

const REPOSITORY_MARK: [&str; 3] = ["crates", "wlbr", "Cargo.toml"];
const PARAMETERS_SUFFIX: &str = "-parameters";
const WARNINGS_IN_ORDER: [SensitiveData; 7] = [
    SensitiveData::Password,
    SensitiveData::PrivateKey,
    SensitiveData::WhatLooksLikeACredential,
    SensitiveData::Token,
    SensitiveData::Document,
    SensitiveData::EmailOrAccount,
    SensitiveData::Phone,
];
const MOST_LINES_OF_A_SECRET_OR_PERSONAL_DATA: usize = 100;
const MOST_LINES_THAT_ONLY_LOOK_LIKE_IT: usize = 10;
const MOST_LINES_WITH_A_LOST_PATH: usize = 10;
const MOST_FILES_WITH_A_LOST_PATH: usize = 10;
const MOST_FILES_WITHOUT_A_URL: usize = 10;
const MOST_FILES_WITH_A_SCREEN_OF_FFUF: usize = 10;
const MOST_SITES: usize = 5;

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
    let reading = describe_reading_of(&reports, &left_out, &sites, &usage);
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

fn describe_reading_of(
    reports: &[SourceReport],
    left_out: &LeftOut,
    sites: &[Site],
    usage: &NameUsage,
) -> String {
    let warnings = WARNINGS_IN_ORDER
        .into_iter()
        .filter_map(|data| describe_lines(data, reports))
        .collect();
    let mut what_to_check = Vec::from_iter(describe_lost_paths(reports, usage));
    if sites.is_empty() {
        what_to_check.extend(describe_sites(usage));
    }
    [
        describe_what_was_read(reports, left_out, sites),
        warnings,
        what_to_check,
    ]
    .iter()
    .filter(|part| !part.is_empty())
    .map(|part| part.join("\n"))
    .collect::<Vec<String>>()
    .join("\n\n")
}

fn describe_what_was_read(
    reports: &[SourceReport],
    left_out: &LeftOut,
    sites: &[Site],
) -> Vec<String> {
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
    description.extend(describe_screens_of_ffuf(reports));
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
    description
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

fn describe_screens_of_ffuf(reports: &[SourceReport]) -> Option<String> {
    let screens: Vec<String> = reports
        .iter()
        .filter(|report| report.found.words_left_out_of_ffuf > 0)
        .map(|report| {
            report
                .path
                .as_deref()
                .map_or_else(|| "entrada padrão".to_owned(), describe_source)
        })
        .collect();
    (!screens.is_empty()).then(|| {
        format!(
            "palavras da tela do ffuf ficaram de fora, porque ela não diz se são caminhos ou senhas; \
             passe o arquivo do -of csv no lugar de: {}",
            first_of(&screens, MOST_FILES_WITH_A_SCREEN_OF_FFUF)
        )
    })
}

fn describe_warning(data: SensitiveData) -> (&'static str, usize) {
    match data {
        SensitiveData::Password => ("senha", MOST_LINES_OF_A_SECRET_OR_PERSONAL_DATA),
        SensitiveData::PrivateKey => ("chave privada", MOST_LINES_OF_A_SECRET_OR_PERSONAL_DATA),
        SensitiveData::Document => ("CPF ou CNPJ", MOST_LINES_OF_A_SECRET_OR_PERSONAL_DATA),
        SensitiveData::EmailOrAccount => {
            ("e-mail ou conta", MOST_LINES_OF_A_SECRET_OR_PERSONAL_DATA)
        }
        SensitiveData::WhatLooksLikeACredential => (
            "cara de credencial, com um pedaço fora da lista",
            MOST_LINES_THAT_ONLY_LOOK_LIKE_IT,
        ),
        SensitiveData::Token => (
            "cara de token ou chave de API",
            MOST_LINES_THAT_ONLY_LOOK_LIKE_IT,
        ),
        SensitiveData::Phone => ("cara de telefone", MOST_LINES_THAT_ONLY_LOOK_LIKE_IT),
    }
}

fn describe_lines(data: SensitiveData, reports: &[SourceReport]) -> Option<String> {
    let (finding, most_in_a_file) = describe_warning(data);
    let mut total = 0;
    let mut places = String::new();
    for report in reports {
        let lines = report.found.lines_with(data);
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

fn describe_lost_paths(reports: &[SourceReport], usage: &NameUsage) -> Option<String> {
    let found: Vec<&TextReport> = reports.iter().map(|report| &report.found).collect();
    let mut lost: Vec<(Option<&Path>, Vec<usize>)> = reports
        .iter()
        .map(|report| report.path.as_deref())
        .zip(line_of_each_lost_path(&found, usage))
        .filter(|(_, lines)| !lines.is_empty())
        .collect();
    lost.sort_by_key(|(_, lines)| Reverse(lines.len()));
    let total: usize = lost.iter().map(|(_, lines)| lines.len()).sum();
    let places: Vec<String> = lost
        .iter()
        .take(MOST_FILES_WITH_A_LOST_PATH)
        .map(|(path, lines)| {
            let line_numbers = describe_line_numbers(lines);
            match path {
                Some(path) => format!(
                    "\n  {}: {}, {line_numbers}",
                    describe_source(path),
                    lines.len()
                ),
                None => format!(" {line_numbers}"),
            }
        })
        .collect();
    let other_files = lost.len().saturating_sub(MOST_FILES_WITH_A_LOST_PATH);
    let rest = if other_files > 0 {
        format!("\n  e mais {other_files} arquivos")
    } else {
        String::new()
    };
    (total > 0).then(|| {
        format!(
            "{total} caminhos entre aspas não deram nome:{}{rest}",
            places.concat()
        )
    })
}

fn describe_line_numbers(lines: &[usize]) -> String {
    let mut lines = lines.to_vec();
    lines.dedup();
    let place = if lines.len() == 1 {
        "na linha"
    } else {
        "nas linhas"
    };
    format!("{place} {}", first_of(&lines, MOST_LINES_WITH_A_LOST_PATH))
}

fn describe_sites(usage: &NameUsage) -> Option<String> {
    let sites = usage.sites();
    let shown = sites.urls_by_shown_site.len();
    let count = shown + sites.hidden_sites;
    let mut description = vec![format!("sem o --host, entraram nomes de {count} sites:")];
    for (site, urls) in sites.urls_by_shown_site.iter().take(MOST_SITES) {
        description.push(format!("{site}: {urls} URLs"));
    }
    if shown > MOST_SITES {
        description.push(format!("e mais {} sites", shown - MOST_SITES));
    }
    if sites.hidden_sites > 0 {
        description.push(format!(
            "{} sites com o nome escondido: {} URLs",
            sites.hidden_sites, sites.urls_of_hidden_sites
        ));
    }
    (count > 1).then(|| description.join("\n  "))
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
