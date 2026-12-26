use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use wlbr::verify::find_problems;

use crate::repository::{LIST_FOLDERS, folder_path};
use crate::text_files::{
    ROOT_HINT, describe_folder_without_lists, describe_list_folder, visit_text_files,
};

fn find_problems_in_folders(folders: &[PathBuf]) -> Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for folder in folders {
        let lists = visit_text_files(folder, describe_list_folder, |path, bytes| {
            for problem in find_problems(bytes) {
                found.push((path.display().to_string(), problem.to_string()));
            }
        })?;
        if lists == 0 {
            bail!(describe_folder_without_lists(folder, ROOT_HINT));
        }
    }
    found.sort();
    Ok(found)
}

pub fn run_verify(root: &Path) -> Result<ExitCode> {
    let folders = LIST_FOLDERS.map(|folder| root.join(folder_path(folder)));
    let problems = find_problems_in_folders(&folders)?;
    if problems.is_empty() {
        eprintln!("listas ok");
        return Ok(ExitCode::SUCCESS);
    }
    for (file, problem) in &problems {
        eprintln!("{file}: {problem}");
    }
    eprintln!("{} problema(s) encontrado(s)", problems.len());
    Ok(ExitCode::FAILURE)
}
