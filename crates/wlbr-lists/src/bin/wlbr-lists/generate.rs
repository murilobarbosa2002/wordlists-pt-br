use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use wlbr::terms::{TermKind, to_file_content};
use wlbr_lists::generate::{
    HandwrittenTerm, build_first_pass, build_list, parse_handwritten, unused_cuts,
    versions_by_suffix,
};

use crate::repository::{
    CONTENT, DIRECTORIES_NAME, LIST_EXTENSION, PARAMETERS, PARAMETERS_NAME, SECTORS, SEEDS,
    native_path,
};
use crate::text_files::{
    ROOT_HINT, describe_leftovers, describe_outdated, describe_reading, describe_written, exists,
    find_leftovers, is_in_sync, remove_list, text_files_in, write_list,
};

const FIRST_PASS_SUFFIX: &str = "-first-pass";

struct GeneratedLists {
    files: Vec<(PathBuf, String)>,
    unused_lists: Vec<PathBuf>,
}

fn read_handwritten_files(files: &[PathBuf]) -> Result<Vec<HandwrittenTerm>> {
    let mut terms = Vec::new();
    for file in files {
        let text = fs::read_to_string(file).with_context(|| describe_reading(file))?;
        terms.extend(parse_handwritten(&text).with_context(|| file.display().to_string())?);
    }
    Ok(terms)
}

fn build_generated_lists(root: &Path) -> Result<GeneratedLists> {
    let list_sources = [
        (TermKind::Path, SECTORS, CONTENT, DIRECTORIES_NAME),
        (TermKind::Parameter, SEEDS, PARAMETERS, PARAMETERS_NAME),
    ];
    let mut files = Vec::new();
    let mut unused = Vec::new();
    for (kind, source_folder, folder, name) in list_sources {
        let sources = text_files_in(&root.join(native_path(source_folder)))?;
        let handwritten = read_handwritten_files(&sources)?;
        let list = build_list(&handwritten, kind);
        if list.is_empty() {
            bail!("nenhum termo em {source_folder}/; {ROOT_HINT}");
        }
        let path_of =
            |suffix: &str| native_path(folder).join(format!("{name}{suffix}.{LIST_EXTENSION}"));
        for (suffix, terms) in versions_by_suffix(&list) {
            files.push((path_of(suffix), to_file_content(terms)));
        }
        unused.extend(unused_cuts(&list).into_iter().map(path_of));
        match kind {
            TermKind::Path => {
                let first_pass = path_of(FIRST_PASS_SUFFIX);
                match build_first_pass(&handwritten, &list) {
                    Some(terms) => files.push((first_pass, to_file_content(&terms))),
                    None => unused.push(first_pass),
                }
            }
            TermKind::Parameter => {}
        }
    }
    Ok(GeneratedLists {
        files,
        unused_lists: unused,
    })
}

fn find_outdated(root: &Path, lists: &GeneratedLists) -> Result<Vec<String>> {
    let mut outdated = Vec::new();
    for (path, content) in &lists.files {
        if !is_in_sync(&root.join(path), content)? {
            outdated.push(path.display().to_string());
        }
    }
    for path in &lists.unused_lists {
        if exists(&root.join(path))? {
            outdated.push(path.display().to_string());
        }
    }
    Ok(outdated)
}

fn known_paths(lists: &GeneratedLists) -> Vec<&Path> {
    lists
        .files
        .iter()
        .map(|(path, _)| path)
        .chain(&lists.unused_lists)
        .map(PathBuf::as_path)
        .collect()
}

pub fn run_generate(root: &Path) -> Result<()> {
    let lists = build_generated_lists(root)?;
    for (path, content) in &lists.files {
        write_list(&root.join(path), content)?;
        eprintln!(
            "{}",
            describe_written(path.display(), content.lines().count())
        );
    }
    for path in &lists.unused_lists {
        let cut = root.join(path);
        if exists(&cut)? {
            remove_list(&cut)?;
            eprintln!(
                "apagado {} (a lista é curta demais para ele)",
                path.display()
            );
        }
    }
    Ok(())
}

pub fn run_generate_check(root: &Path) -> Result<ExitCode> {
    let lists = build_generated_lists(root)?;
    let outdated = find_outdated(root, &lists)?;
    if !outdated.is_empty() {
        eprintln!("{}", describe_outdated(&outdated.join(", "), "generate"));
    }
    let leftovers = find_leftovers(root, &known_paths(&lists))?;
    if !leftovers.is_empty() {
        eprintln!("{}", describe_leftovers(&leftovers.join(", "), "generate"));
    }
    if outdated.is_empty() && leftovers.is_empty() {
        eprintln!("listas geradas em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    Ok(ExitCode::FAILURE)
}
