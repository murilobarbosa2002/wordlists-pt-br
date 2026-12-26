use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use wlbr::combine::combine;
use wlbr::terms::to_file_content;

const COMBINED_LIST: &str = "combined/directories.txt";
const SOURCES_IN_ORDER: [&str; 3] = [
    "content/directories.txt",
    "third-party/raft/raft-medium-directories.txt",
    "third-party/seclists/common_pt-br.txt",
];

fn render(root: &Path) -> Result<String> {
    let sources = SOURCES_IN_ORDER
        .iter()
        .map(|source| {
            let path = root.join(source);
            fs::read_to_string(&path).with_context(|| format!("lendo {}", path.display()))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(to_file_content(&combine(&sources)))
}

fn write_combined(root: &Path) -> Result<(PathBuf, usize)> {
    let content = render(root)?;
    let target = root.join(COMBINED_LIST);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("criando a pasta {}", parent.display()))?;
    }
    fs::write(&target, &content).with_context(|| format!("escrevendo {}", target.display()))?;
    Ok((target, content.lines().count()))
}

fn is_in_sync(root: &Path) -> Result<bool> {
    let expected = render(root)?;
    let target = root.join(COMBINED_LIST);
    match fs::read(&target) {
        Ok(current) => Ok(current == expected.as_bytes()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| format!("lendo {}", target.display())),
    }
}

pub fn run_combine(root: &Path, check: bool) -> Result<ExitCode> {
    if !check {
        let (_, lines) = write_combined(root)?;
        eprintln!("escrito {COMBINED_LIST} ({lines} linhas)");
        return Ok(ExitCode::SUCCESS);
    }
    if is_in_sync(root)? {
        eprintln!("lista combinada em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("fora de sincronia (rode `wlbr combine`): {COMBINED_LIST}");
    Ok(ExitCode::from(1))
}
