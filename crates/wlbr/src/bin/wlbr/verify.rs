use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use wlbr::verify::find_problems;

use crate::text_files::{describe_list_folder, visit_text_files};

fn find_problems_in_folders(folders: &[PathBuf]) -> Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for folder in folders {
        let mut has_a_list = false;
        visit_text_files(folder, describe_list_folder, |path, bytes| {
            has_a_list = true;
            for problem in find_problems(bytes) {
                found.push((path.display().to_string(), problem));
            }
        })?;
        if !has_a_list {
            bail!(
                "nenhuma lista em {}; confira a opção --root",
                folder.display()
            );
        }
    }
    found.sort();
    Ok(found)
}

pub fn run_verify(root: &Path) -> Result<ExitCode> {
    let folders = [
        "sectors",
        "seeds",
        "content",
        "parameters",
        "frameworks",
        "combined",
    ]
    .map(|folder| root.join(folder));
    let problems = find_problems_in_folders(&folders)?;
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
