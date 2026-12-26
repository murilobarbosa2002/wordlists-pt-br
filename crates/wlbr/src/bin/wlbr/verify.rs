use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use wlbr::verify::find_problems_in_folders;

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
