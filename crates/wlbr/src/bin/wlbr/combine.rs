use std::fs;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};
use wlbr::combine::combine;
use wlbr::terms::to_file_content;

use crate::text_files::{describe_reading, is_in_sync, write_list};

const COMBINED_LIST: &str = "combined/directories.txt";
const SOURCES_IN_ORDER: [&str; 3] = [
    "content/directories.txt",
    "third-party/raft/raft-medium-directories.txt",
    "third-party/seclists/common_pt-br.txt",
];

fn build_combined_list(root: &Path) -> Result<String> {
    let sources = SOURCES_IN_ORDER
        .iter()
        .map(|source| {
            let path = root.join(source);
            fs::read_to_string(&path).with_context(|| describe_reading(&path))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(to_file_content(&combine(&sources)))
}

pub fn run_combine(root: &Path, check: bool) -> Result<ExitCode> {
    let content = build_combined_list(root)?;
    let list = root.join(COMBINED_LIST);
    if !check {
        write_list(&list, &content)?;
        eprintln!(
            "escrito {COMBINED_LIST} ({} linhas)",
            content.lines().count()
        );
        return Ok(ExitCode::SUCCESS);
    }
    if is_in_sync(&list, &content)? {
        eprintln!("lista combinada em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("fora de sincronia (rode `wlbr combine`): {COMBINED_LIST}");
    Ok(ExitCode::from(1))
}
