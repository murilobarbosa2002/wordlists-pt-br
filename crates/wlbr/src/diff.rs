use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result};

pub fn read_terms_in_folder(root: &Path) -> Result<HashSet<String>> {
    let mut terms = HashSet::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let describe = || format!("lendo {}", folder.display());
        for entry in std::fs::read_dir(&folder).with_context(describe)? {
            let path = entry.with_context(describe)?.path();
            let details =
                std::fs::metadata(&path).with_context(|| format!("lendo {}", path.display()))?;
            if details.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "txt") {
                let bytes =
                    std::fs::read(&path).with_context(|| format!("lendo {}", path.display()))?;
                terms.extend(seclists_terms(&String::from_utf8_lossy(&bytes)));
            }
        }
    }
    Ok(terms)
}

pub fn seclists_terms(text: &str) -> impl Iterator<Item = String> {
    text.lines()
        .map(|line| as_compared(line.trim()))
        .filter(|term| !term.is_empty() && !term.starts_with('#'))
}

fn as_compared(term: &str) -> String {
    term.trim_start_matches('/').to_lowercase()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Comparison {
    pub total: usize,
    pub already_covered: usize,
    pub new_terms: Vec<String>,
}

impl Comparison {
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "contagens de listas cabem com folga em f64"
    )]
    pub fn overlap_percentage(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.already_covered as f64 * 100.0 / self.total as f64
        }
    }
}

#[must_use]
#[allow(
    clippy::implicit_hasher,
    reason = "API interna: o conjunto sempre usa o hasher padrão"
)]
pub fn compare(list: &[String], seclists: &HashSet<String>) -> Comparison {
    let mut new_terms = Vec::new();
    let mut already_covered = 0;
    for term in list {
        if seclists.contains(&as_compared(term)) {
            already_covered += 1;
        } else {
            new_terms.push(term.clone());
        }
    }
    Comparison {
        total: list.len(),
        already_covered,
        new_terms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_overlap_and_lists_new_terms() {
        let seclists: HashSet<String> = ["admin", "login"]
            .iter()
            .map(|term| (*term).to_owned())
            .collect();
        let comparison = compare(
            &[
                "admin".into(),
                "painel".into(),
                "/Login".into(),
                "boleto".into(),
            ],
            &seclists,
        );
        assert_eq!(comparison.already_covered, 2);
        assert_eq!(comparison.new_terms, ["painel", "boleto"]);
        assert!((comparison.overlap_percentage() - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_seclists_line_loses_the_leading_slashes_and_the_case() {
        let terms: Vec<String> =
            seclists_terms("# lista\n\n/\n  /Admin \n//Órgão\nlogin/\n/#topo\n").collect();
        assert_eq!(terms, ["admin", "órgão", "login/"]);
    }

    #[test]
    fn an_empty_list_does_not_divide_by_zero() {
        let comparison = compare(&[], &HashSet::new());
        assert!(comparison.overlap_percentage().abs() < f64::EPSILON);
    }
}
