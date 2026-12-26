use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use wlbr::diff::{compare, seclists_terms};
use wlbr::terms::parse_terms;

fn read_terms_in_folder(root: &Path) -> Result<HashSet<String>> {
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

pub fn run_diff(seclists: &Path, list: &Path) -> Result<()> {
    let seclists_terms = read_terms_in_folder(seclists)?;
    let terms = parse_terms(
        &fs::read_to_string(list).with_context(|| format!("lendo {}", list.display()))?,
    );
    let comparison = compare(&terms, &seclists_terms);
    println!("| Lista | Termos | Já no `SecLists` | Novos | Sobreposição |");
    println!("| --- | --- | --- | --- | --- |");
    println!(
        "| `{}` | {} | {} | {} | {:.1}% |",
        list.display(),
        comparison.total,
        comparison.already_covered,
        comparison.new_terms.len(),
        comparison.overlap_percentage()
    );
    Ok(())
}
