use std::collections::{BTreeMap, HashSet};
use std::fmt::Display;
use std::fs::{self, File, FileType};
use std::io::{self, BufRead, BufReader, IsTerminal, Read, stdin};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use wlbr::target::LoneWord;
use wlbr::text_decoding::{SAMPLE_LENGTH, decode_file, looks_like_text};

use crate::target::{has_the_repository_mark, is_inside_the_repository};
use crate::text_files::{describe_opening, describe_reading};

pub struct Source {
    pub path: Option<PathBuf>,
    pub text: String,
    pub lone_word: LoneWord,
}

#[derive(Default)]
pub struct LeftOut {
    pub not_text: BTreeMap<String, usize>,
    pub unread: Vec<String>,
}

impl LeftOut {
    fn skip(&mut self, path: &Path, reason: impl Display) {
        self.unread
            .push(format!("{}: {reason}", describe_source(path)));
    }
}

pub fn visit_sources(chosen: &[PathBuf], mut visit: impl FnMut(Source)) -> Result<LeftOut> {
    let mut left_out = LeftOut::default();
    if chosen.is_empty() {
        visit(Source {
            path: None,
            text: read_standard_input()?,
            lone_word: LoneWord::IsAPath,
        });
        return Ok(left_out);
    }
    let mut seen = HashSet::new();
    let (folders, files): (Vec<&PathBuf>, Vec<&PathBuf>) =
        chosen.iter().partition(|path| path.is_dir());
    for path in files {
        if seen.insert(real_path_outside_the_repository(path)?) {
            let bytes = fs::read(path).with_context(|| describe_reading(path))?;
            visit(Source {
                path: Some(path.clone()),
                text: decode_file(&bytes),
                lone_word: LoneWord::IsAPath,
            });
        }
    }
    for folder in folders {
        real_path_outside_the_repository(folder)?;
        for path in files_below(folder, &mut left_out)? {
            if !seen.insert(path.canonicalize().unwrap_or_else(|_| path.clone())) {
                continue;
            }
            match read_if_text(&path) {
                Ok(Some(text)) => visit(Source {
                    path: Some(path),
                    text,
                    lone_word: LoneWord::IsIgnored,
                }),
                Ok(None) => *left_out.not_text.entry(extension_of(&path)).or_insert(0) += 1,
                Err(error) => left_out.skip(&path, error),
            }
        }
    }
    Ok(left_out)
}

fn read_standard_input() -> Result<String> {
    let mut input = stdin();
    if input.is_terminal() {
        bail!("passe um arquivo ou uma pasta com --urls ou envie as URLs pela entrada padrão");
    }
    let mut bytes = Vec::new();
    input
        .read_to_end(&mut bytes)
        .context("lendo a entrada padrão")?;
    Ok(decode_file(&bytes))
}

fn real_path_outside_the_repository(path: &Path) -> Result<PathBuf> {
    let real_path = path
        .canonicalize()
        .with_context(|| describe_reading(path))?;
    let folder = if real_path.is_dir() {
        &real_path
    } else {
        real_path.parent().unwrap_or(&real_path)
    };
    if is_inside_the_repository(folder)? {
        bail!(
            "{} tem dados do alvo e está dentro do repositório das listas, que é público; mova para \
             fora dele",
            path.display()
        );
    }
    Ok(real_path)
}

fn files_below(chosen: &Path, left_out: &mut LeftOut) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![chosen.to_owned()];
    while let Some(folder) = pending.pop() {
        match entries_outside_the_repository(&folder) {
            Ok(entries) => {
                for (path, kind) in entries {
                    if kind.is_file() {
                        files.push(path);
                    } else if !kind.is_dir() {
                        left_out.skip(&path, "é um atalho ou um item especial");
                    } else if starts_with_a_dot(&path) {
                        left_out.skip(&path, "o nome começa com ponto");
                    } else {
                        pending.push(path);
                    }
                }
            }
            Err(error) if folder == chosen => {
                return Err(error).with_context(|| describe_opening(&folder));
            }
            Err(error) => left_out.skip(&folder, error.root_cause()),
        }
    }
    if files.is_empty() {
        left_out.skip(chosen, "nenhum arquivo para ler");
    }
    files.sort();
    Ok(files)
}

fn entries_outside_the_repository(folder: &Path) -> Result<Vec<(PathBuf, FileType)>> {
    if has_the_repository_mark(folder)? {
        bail!("é o repositório das listas");
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        entries.push((entry.path(), entry.file_type()?));
    }
    Ok(entries)
}

fn starts_with_a_dot(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
}

fn read_if_text(path: &Path) -> io::Result<Option<String>> {
    let mut file = BufReader::with_capacity(SAMPLE_LENGTH, File::open(path)?);
    if !looks_like_text(file.fill_buf()?) {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some(decode_file(&bytes)))
}

fn extension_of(path: &Path) -> String {
    path.extension().map_or_else(
        || "sem extensão".to_owned(),
        |extension| format!(".{}", extension.to_string_lossy()),
    )
}

pub fn describe_source(path: &Path) -> String {
    let name = path
        .display()
        .to_string()
        .replace(char::is_control, "\u{fffd}");
    match name.split_once(['?', '@']) {
        Some((page, query)) if query.contains('=') => format!("{page}..."),
        _ => name,
    }
}
