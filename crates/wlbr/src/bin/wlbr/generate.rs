use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use wlbr::generate::{
    HandwrittenTerm, build_list, parse_handwritten, unused_cuts, versions_by_suffix,
};
use wlbr::terms::{TermKind, to_file_content};

use crate::repository::{
    CONTENT, DIRECTORIES_NAME, LIST_EXTENSION, PARAMETERS, PARAMETERS_NAME, SECTORS, SEEDS,
    folder_path,
};
use crate::text_files::{
    ROOT_HINT, describe_outdated, describe_reading, describe_written, exists, is_in_sync,
    remove_list, text_files_in, write_list,
};

struct GeneratedLists {
    files: Vec<(PathBuf, String)>,
    unused_cuts: Vec<PathBuf>,
}

fn read_handwritten_files(files: &[PathBuf]) -> Result<Vec<HandwrittenTerm>> {
    let mut terms = Vec::new();
    for file in files {
        terms.extend(parse_handwritten(
            &fs::read_to_string(file).with_context(|| describe_reading(file))?,
        ));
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
        let sources = text_files_in(&root.join(folder_path(source_folder)))?;
        let list = build_list(&read_handwritten_files(&sources)?, kind);
        if list.is_empty() {
            bail!("nenhum termo em {source_folder}/; {ROOT_HINT}");
        }
        let path_of =
            |suffix: &str| folder_path(folder).join(format!("{name}{suffix}.{LIST_EXTENSION}"));
        for (suffix, terms) in versions_by_suffix(&list) {
            files.push((path_of(suffix), to_file_content(terms)));
        }
        unused.extend(unused_cuts(&list).into_iter().map(path_of));
    }
    Ok(GeneratedLists {
        files,
        unused_cuts: unused,
    })
}

fn find_outdated(root: &Path, lists: &GeneratedLists) -> Result<Vec<String>> {
    let mut outdated = Vec::new();
    for (path, content) in &lists.files {
        if !is_in_sync(&root.join(path), content)? {
            outdated.push(path.display().to_string());
        }
    }
    for path in &lists.unused_cuts {
        if exists(&root.join(path))? {
            outdated.push(path.display().to_string());
        }
    }
    Ok(outdated)
}

fn write_lists(root: &Path, lists: &GeneratedLists) -> Result<()> {
    for (path, content) in &lists.files {
        write_list(&root.join(path), content)?;
        eprintln!(
            "{}",
            describe_written(path.display(), content.lines().count())
        );
    }
    for path in &lists.unused_cuts {
        let cut = root.join(path);
        if exists(&cut)? {
            remove_list(&cut)?;
            eprintln!(
                "apagado {} (a lista não alcança esse corte)",
                path.display()
            );
        }
    }
    Ok(())
}

pub fn run_generate(root: &Path, check: bool) -> Result<ExitCode> {
    let lists = build_generated_lists(root)?;
    if check {
        let outdated = find_outdated(root, &lists)?;
        if outdated.is_empty() {
            eprintln!("listas geradas em sincronia");
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!("{}", describe_outdated(&outdated.join(", "), "generate"));
        return Ok(ExitCode::FAILURE);
    }
    write_lists(root, &lists)?;
    Ok(ExitCode::SUCCESS)
}
