use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use wlbr::verify::find_problems;

fn find_problems_in_folders(roots: &[&Path]) -> Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for root in roots {
        let mut has_a_list = false;
        let mut pending = vec![root.to_path_buf()];
        while let Some(folder) = pending.pop() {
            let describe = || {
                format!(
                    "abrindo a pasta {}; confira a opção --root",
                    folder.display()
                )
            };
            for entry in std::fs::read_dir(&folder).with_context(describe)? {
                let path = entry.with_context(describe)?.path();
                let details = std::fs::metadata(&path)
                    .with_context(|| format!("lendo {}", path.display()))?;
                if details.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|extension| extension == "txt") {
                    has_a_list = true;
                    let bytes = std::fs::read(&path)
                        .with_context(|| format!("lendo {}", path.display()))?;
                    for problem in find_problems(&bytes) {
                        found.push((path.display().to_string(), problem));
                    }
                }
            }
        }
        if !has_a_list {
            bail!(
                "nenhuma lista em {}; confira a opção --root",
                root.display()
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
