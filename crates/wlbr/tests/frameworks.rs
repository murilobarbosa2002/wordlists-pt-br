use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn repository_root() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..")
}

fn names_in(folder: &Path, prefix: &str) -> BTreeSet<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
        })
        .map(|path| format!("{prefix}{}", path.file_stem().unwrap().to_str().unwrap()))
        .collect()
}

fn framework_lists() -> BTreeSet<String> {
    let folder = repository_root().join("lists/frameworks");
    let mut names = names_in(&folder, "");
    names.extend(names_in(&folder.join("br"), "br/"));
    names
}

fn names_between(text: &str, start: &str, end: &str) -> Vec<String> {
    text.split(start)
        .skip(1)
        .filter_map(|rest| rest.split_once(end))
        .map(|(name, _)| name.to_owned())
        .collect()
}

fn assert_lists_each_file_once(document: &str, start: &str, end: &str) {
    let text = fs::read_to_string(repository_root().join(document)).unwrap();
    let mut listed = names_between(&text, start, end);
    listed.sort();
    let expected: Vec<String> = framework_lists().into_iter().collect();
    assert_eq!(listed, expected, "{document}");
}

#[test]
fn index_links_every_list_exactly_once() {
    assert_lists_each_file_once("lists/frameworks/README.md", "[`", "`](");
}

#[test]
fn every_list_declares_its_sources() {
    assert_lists_each_file_once("docs/framework-sources.md", "\n| `", "` |");
}

#[test]
fn every_term_can_be_appended_to_a_url() {
    for name in framework_lists() {
        let path = repository_root().join(format!("lists/frameworks/{name}.txt"));
        for term in fs::read_to_string(&path).unwrap().lines() {
            assert!(!term.starts_with(['/', '#']), "{name}: {term}");
            assert!(!term.ends_with('/'), "{name}: {term}");
            assert!(!term.contains("://"), "{name}: {term}");
            assert!(!term.contains(char::is_whitespace), "{name}: {term}");
        }
    }
}
