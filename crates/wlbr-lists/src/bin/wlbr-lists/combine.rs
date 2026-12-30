use std::fs;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};
use wlbr::terms::to_file_content;
use wlbr_lists::combine::combine;

use crate::repository::{COMBINED, CONTENT, DIRECTORIES_NAME, LIST_EXTENSION, native_path};
use crate::text_files::{
    describe_leftovers, describe_outdated, describe_reading, describe_written, find_leftovers,
    is_in_sync, write_list,
};

const RAFT_LIST: &str = "third-party/raft/raft-medium-directories.txt";
const SECLISTS_LIST: &str = "third-party/seclists/common_pt-br.txt";

fn directories_list_in(folder: &str) -> String {
    format!("{folder}/{DIRECTORIES_NAME}.{LIST_EXTENSION}")
}

fn build_combined_list(root: &Path) -> Result<String> {
    let own_list = directories_list_in(CONTENT);
    let sources_in_order = [own_list.as_str(), RAFT_LIST, SECLISTS_LIST];
    let sources = sources_in_order
        .iter()
        .map(|source| {
            let path = root.join(native_path(source));
            fs::read_to_string(&path).with_context(|| describe_reading(&path))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(to_file_content(&combine(&sources)))
}

pub fn run_combine(root: &Path) -> Result<()> {
    let content = build_combined_list(root)?;
    let combined_list = directories_list_in(COMBINED);
    write_list(&root.join(native_path(&combined_list)), &content)?;
    eprintln!(
        "{}",
        describe_written(&combined_list, content.lines().count())
    );
    Ok(())
}

pub fn run_combine_check(root: &Path) -> Result<ExitCode> {
    let content = build_combined_list(root)?;
    let combined_list = directories_list_in(COMBINED);
    let path = native_path(&combined_list);
    let in_sync = is_in_sync(&root.join(&path), &content)?;
    if !in_sync {
        eprintln!("{}", describe_outdated(&combined_list, "combine"));
    }
    let leftovers = find_leftovers(root, &[path.as_path()])?;
    if !leftovers.is_empty() {
        eprintln!("{}", describe_leftovers(&leftovers.join(", "), "combine"));
    }
    if in_sync && leftovers.is_empty() {
        eprintln!("lista combinada em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    Ok(ExitCode::FAILURE)
}
