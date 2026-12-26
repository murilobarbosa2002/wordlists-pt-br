use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::generate::to_file_content;
use crate::pii::contains_personal_data;

pub const COMBINED_LIST: &str = "combined/directories.txt";
pub const SOURCES_IN_ORDER: [&str; 3] = [
    "content/directories.txt",
    "third-party/raft/raft-medium-directories.txt",
    "third-party/seclists/common_pt-br.txt",
];

#[must_use]
pub fn combine(sources: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    sources
        .iter()
        .flat_map(|source| source.lines())
        .map(|line| line.trim().trim_matches('/'))
        .filter(|term| !term.is_empty() && !term.contains(is_blank_or_invisible))
        .filter(|term| !contains_personal_data(term))
        .filter(|term| seen.insert((*term).to_owned()))
        .map(str::to_owned)
        .collect()
}

fn is_blank_or_invisible(character: char) -> bool {
    character.is_whitespace()
        || character.is_control()
        || matches!(character, '\u{200b}'..='\u{200f}' | '\u{feff}')
}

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

pub fn write_combined(root: &Path) -> Result<(PathBuf, usize)> {
    let content = render(root)?;
    let target = root.join(COMBINED_LIST);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("criando a pasta {}", parent.display()))?;
    }
    fs::write(&target, &content).with_context(|| format!("escrevendo {}", target.display()))?;
    Ok((target, content.lines().count()))
}

pub fn is_in_sync(root: &Path) -> Result<bool> {
    let expected = render(root)?;
    let target = root.join(COMBINED_LIST);
    match fs::read(&target) {
        Ok(current) => Ok(current == expected.as_bytes()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| format!("lendo {}", target.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources(lists: &[&str]) -> Vec<String> {
        lists.iter().map(|list| (*list).to_owned()).collect()
    }

    #[test]
    fn keeps_source_order_and_the_first_occurrence() {
        let combined = combine(&sources(&[
            "login\npainel\n",
            "images\nlogin\n",
            "painel\nuau\n",
        ]));
        assert_eq!(combined, ["login", "painel", "images", "uau"]);
    }

    #[test]
    fn keeps_terms_that_differ_only_in_case() {
        assert_eq!(
            combine(&sources(&["admin\n", "Admin\n"])),
            ["admin", "Admin"]
        );
    }

    #[test]
    fn trims_outer_slashes_and_drops_blank_lines() {
        assert_eq!(
            combine(&sources(&["/admin/\n\n", "/\nweb/app\n"])),
            ["admin", "web/app"]
        );
    }

    #[test]
    fn drops_terms_with_invisible_characters() {
        assert_eq!(
            combine(&sources(&["error\u{1f}_log\n\u{200e}\nok\n"])),
            ["ok"]
        );
    }

    #[test]
    fn drops_terms_with_inner_whitespace_or_personal_data() {
        let combined = combine(&sources(&[
            "my files\njoao@exemplo.com.br\n529.982.247-25\nok\n",
        ]));
        assert_eq!(combined, ["ok"]);
    }
}
