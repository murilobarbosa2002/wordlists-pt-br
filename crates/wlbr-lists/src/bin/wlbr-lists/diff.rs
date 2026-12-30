use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use wlbr_lists::diff::{compare, seclists_terms};
use wlbr_lists::term_lines::parse_terms;

use crate::text_files::{describe_folder_without_lists, describe_reading, visit_text_files};

fn read_seclists_terms(folder: &Path) -> Result<HashSet<String>> {
    let mut terms = HashSet::new();
    let lists = visit_text_files(folder, describe_reading, |_, bytes| {
        terms.extend(seclists_terms(&String::from_utf8_lossy(bytes)));
    })?;
    if lists == 0 {
        bail!(describe_folder_without_lists(
            folder,
            "confira a opção --seclists"
        ));
    }
    Ok(terms)
}

pub fn run_diff(seclists: &Path, list: &Path) -> Result<()> {
    let seclists_terms = read_seclists_terms(seclists)?;
    let terms = parse_terms(&fs::read_to_string(list).with_context(|| describe_reading(list))?);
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
