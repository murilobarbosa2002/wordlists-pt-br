use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use wlbr::generate::{
    HandwrittenTerm, TOP_1K, TOP_10K, build_list, parse_handwritten, to_file_content,
};
use wlbr::url_terms::TermKind;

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
    let describe = || {
        format!(
            "abrindo a pasta {}; confira a opção --root",
            folder.display()
        )
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).with_context(describe)? {
        let path = entry.with_context(describe)?.path();
        if path.extension().is_some_and(|extension| extension == "txt") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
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

pub fn run_generate(root: &Path, check: bool) -> Result<ExitCode> {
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
    Ok(ExitCode::SUCCESS)
}
