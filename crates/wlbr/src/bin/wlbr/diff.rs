use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use wlbr::diff::{compare, read_terms_in_folder};
use wlbr::generate::parse_terms;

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
