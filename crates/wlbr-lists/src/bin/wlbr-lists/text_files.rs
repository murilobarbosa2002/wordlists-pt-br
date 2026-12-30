use std::collections::BTreeSet;
use std::fmt::Display;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::repository::LIST_EXTENSION;

pub const ROOT_HINT: &str = "confira a opção --root";

fn entries_in(
    folder: &Path,
    description: String,
) -> Result<impl Iterator<Item = Result<(PathBuf, Metadata)>>> {
    let entries = fs::read_dir(folder).with_context(|| description.clone())?;
    Ok(entries.map(move |entry| {
        let path = entry.with_context(|| description.clone())?.path();
        let details = fs::metadata(&path).with_context(|| describe_reading(&path))?;
        Ok((path, details))
    }))
}

pub fn text_files_in(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in entries_in(folder, describe_list_folder(folder))? {
        let (path, details) = entry?;
        if details.is_dir() {
            bail!(
                "{} é uma subpasta, que o generate não lê; ponha as listas direto em {}",
                path.display(),
                folder.display()
            );
        }
        if is_text_file(&path) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

pub fn visit_text_files(
    root: &Path,
    describe_folder: impl Fn(&Path) -> String,
    mut visit: impl FnMut(&Path, &[u8]),
) -> Result<usize> {
    let mut visited = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in entries_in(&folder, describe_folder(&folder))? {
            let (path, details) = entry?;
            if details.is_dir() {
                pending.push(path);
            } else if is_text_file(&path) {
                let bytes = fs::read(&path).with_context(|| describe_reading(&path))?;
                visit(&path, &bytes);
                visited += 1;
            }
        }
    }
    Ok(visited)
}

pub fn entries_outside(list_folders: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let parents: BTreeSet<&Path> = list_folders
        .iter()
        .filter_map(|folder| folder.parent())
        .collect();
    let mut outside = Vec::new();
    for parent in parents {
        for entry in entries_in(parent, describe_list_folder(parent))? {
            let (path, details) = entry?;
            let is_unknown = if details.is_dir() {
                !list_folders.contains(&path)
            } else {
                is_text_file(&path)
            };
            if is_unknown {
                outside.push(path);
            }
        }
    }
    Ok(outside)
}

pub fn find_leftovers(root: &Path, known: &[&Path]) -> Result<Vec<String>> {
    let folders: BTreeSet<&Path> = known.iter().filter_map(|path| path.parent()).collect();
    let mut leftovers = Vec::new();
    for folder in folders {
        let folder = root.join(folder);
        if !exists(&folder)? {
            continue;
        }
        visit_text_files(&folder, describe_list_folder, |path, _| {
            let path = path.strip_prefix(root).unwrap_or(path);
            if !known.contains(&path) {
                leftovers.push(path.display().to_string());
            }
        })?;
    }
    leftovers.sort();
    Ok(leftovers)
}

pub fn is_in_sync(list: &Path, content: &str) -> Result<bool> {
    match fs::read(list) {
        Ok(current) => Ok(current == content.as_bytes()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| describe_reading(list)),
    }
}

pub fn write_list(list: &Path, content: &str) -> Result<()> {
    if let Some(folder) = list.parent() {
        fs::create_dir_all(folder)
            .with_context(|| format!("criando a pasta {}", folder.display()))?;
    }
    fs::write(list, content).with_context(|| describe_writing(list))
}

pub fn remove_list(list: &Path) -> Result<()> {
    fs::remove_file(list).with_context(|| format!("apagando {}", list.display()))
}

pub fn exists(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| describe_searching(path)),
    }
}

pub fn describe_list_folder(folder: &Path) -> String {
    format!("{}; {ROOT_HINT}", describe_opening(folder))
}

pub fn describe_folder_without_lists(folder: &Path, hint: &str) -> String {
    format!("nenhuma lista em {}; {hint}", folder.display())
}

pub fn describe_opening(folder: &Path) -> String {
    format!("abrindo a pasta {}", folder.display())
}

pub fn describe_searching(path: &Path) -> String {
    format!("procurando {}", path.display())
}

pub fn describe_writing(path: &Path) -> String {
    format!("escrevendo {}", path.display())
}

pub fn describe_written(list: impl Display, lines: usize) -> String {
    format!("escrito {list} ({lines} linhas)")
}

pub fn describe_reading(path: &Path) -> String {
    format!("lendo {}", path.display())
}

pub fn describe_outdated(lists: &str, command: &str) -> String {
    format!("fora de sincronia (rode `cargo run -p wlbr-lists -- {command}`): {lists}")
}

pub fn describe_leftovers(lists: &str, command: &str) -> String {
    format!("o `wlbr-lists {command}` não gera (apague, ou mova para a pasta certa): {lists}")
}

fn is_text_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(LIST_EXTENSION))
}
