use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use wlbr::generate::{HandwrittenTerm, build_list, parse_handwritten, versions_by_suffix};
use wlbr::terms::{TermKind, to_file_content};

use crate::text_files::{describe_reading, is_in_sync, text_files_in, write_list};

fn read_handwritten_files(files: &[PathBuf]) -> Result<Vec<HandwrittenTerm>> {
    let mut terms = Vec::new();
    for file in files {
        terms.extend(parse_handwritten(
            &fs::read_to_string(file).with_context(|| describe_reading(file))?,
        ));
    }
    Ok(terms)
}

fn build_generated_files(root: &Path) -> Result<Vec<(PathBuf, String)>> {
    let list_sources = [
        (TermKind::Path, "sectors", "content", "directories"),
        (TermKind::Parameter, "seeds", "parameters", "parameters"),
    ];
    let mut generated = Vec::new();
    for (kind, source_folder, folder, name) in list_sources {
        let sources = text_files_in(&root.join(source_folder))?;
        let list = build_list(&read_handwritten_files(&sources)?, kind);
        if list.is_empty() {
            bail!("nenhum termo em {source_folder}/; confira a opção --root");
        }
        for (suffix, terms) in versions_by_suffix(&list) {
            let path = PathBuf::from(folder).join(format!("{name}{suffix}.txt"));
            generated.push((path, to_file_content(terms)));
        }
    }
    Ok(generated)
}

fn find_outdated(root: &Path, generated: &[(PathBuf, String)]) -> Result<Vec<String>> {
    let mut outdated = Vec::new();
    for (path, content) in generated {
        if !is_in_sync(&root.join(path), content)? {
            outdated.push(path.display().to_string());
        }
    }
    Ok(outdated)
}

fn write_lists(root: &Path, generated: &[(PathBuf, String)]) -> Result<()> {
    for (path, content) in generated {
        write_list(&root.join(path), content)?;
        eprintln!(
            "escrito {} ({} linhas)",
            path.display(),
            content.lines().count()
        );
    }
    Ok(())
}

pub fn run_generate(root: &Path, check: bool) -> Result<ExitCode> {
    let generated = build_generated_files(root)?;
    if check {
        let outdated = find_outdated(root, &generated)?;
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
    write_lists(root, &generated)?;
    Ok(ExitCode::SUCCESS)
}
