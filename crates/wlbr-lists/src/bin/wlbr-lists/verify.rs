use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use wlbr_lists::verify::{ListKind, find_problems};

use crate::repository::{LIST_FOLDERS, native_path};
use crate::text_files::{
    ROOT_HINT, describe_folder_without_lists, describe_list_folder, entries_outside,
    visit_text_files,
};

fn find_problems_in_folders(folders: &[(PathBuf, ListKind)]) -> Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for (folder, kind) in folders {
        let lists = visit_text_files(folder, describe_list_folder, |path, bytes| {
            for problem in find_problems(bytes, *kind) {
                found.push((path.display().to_string(), problem.to_string()));
            }
        })?;
        if lists == 0 {
            bail!(describe_folder_without_lists(folder, ROOT_HINT));
        }
    }
    let paths: Vec<PathBuf> = folders.iter().map(|(folder, _)| folder.clone()).collect();
    for path in entries_outside(&paths)? {
        let problem = "o verify não conhece este caminho; mova-o para uma das pastas de listas ou \
                       cadastre a pasta nova (veja docs/contributing/lists.md)";
        found.push((path.display().to_string(), problem.to_owned()));
    }
    found.sort();
    Ok(found)
}

pub fn run_verify(root: &Path) -> Result<ExitCode> {
    let folders = LIST_FOLDERS.map(|(folder, kind)| (root.join(native_path(folder)), kind));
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
