use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

fn repository_root() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..")
}

fn third_party_folders() -> Vec<PathBuf> {
    fs::read_dir(repository_root().join("third-party"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect()
}

fn third_party_lists() -> BTreeSet<String> {
    let mut lists = BTreeSet::new();
    for folder in third_party_folders() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
            {
                let folder_name = folder.file_name().unwrap().to_str().unwrap();
                let file_name = path.file_name().unwrap().to_str().unwrap();
                lists.insert(format!("{folder_name}/{file_name}"));
            }
        }
    }
    lists
}

fn matches_pattern(pattern: &str, file: &str) -> bool {
    let expression = regex::escape(pattern)
        .replace(r"\*\*", ".*")
        .replace(r"\*", "[^/]*");
    regex::Regex::new(&format!("^{expression}$"))
        .unwrap()
        .is_match(file)
}

fn license_of(file: &str) -> String {
    assert!(repository_root().join(file).is_file(), "{file} não existe");
    let content = fs::read_to_string(repository_root().join("REUSE.toml")).unwrap();
    let declaration: toml::Table = content.parse().unwrap();
    declaration["annotations"]
        .as_array()
        .unwrap()
        .iter()
        .rfind(|annotation| matches_pattern(annotation["path"].as_str().unwrap(), file))
        .unwrap()["SPDX-License-Identifier"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn declared_license(path: &str) -> String {
    let content = fs::read_to_string(repository_root().join("REUSE.toml")).unwrap();
    let declaration: toml::Table = content.parse().unwrap();
    let annotation = declaration["annotations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|annotation| annotation["path"].as_str() == Some(path))
        .unwrap_or_else(|| panic!("{path} sem anotação própria no REUSE.toml"));
    assert_eq!(
        annotation["precedence"].as_str(),
        Some("override"),
        "{path}"
    );
    annotation["SPDX-License-Identifier"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

#[test]
fn third_party_lists_match_the_recorded_checksums() {
    let folder = repository_root().join("third-party");
    let checksums = fs::read_to_string(folder.join("SHA256SUMS")).unwrap();
    let entries: Vec<_> = checksums
        .lines()
        .filter_map(|line| line.split_once("  "))
        .collect();
    let recorded: BTreeSet<_> = entries.iter().map(|(_, name)| (*name).to_owned()).collect();
    assert_eq!(recorded, third_party_lists());
    for (expected, name) in entries {
        let content = fs::read(folder.join(name)).unwrap();
        assert_eq!(hex(&Sha256::digest(&content)), expected, "{name}");
    }
}

#[test]
fn every_third_party_folder_carries_its_license_text() {
    for folder in third_party_folders() {
        assert!(
            folder.join("COPYING").is_file() || folder.join("LICENSE").is_file(),
            "{} sem COPYING nem LICENSE",
            folder.display()
        );
    }
    let folder = repository_root().join("third-party");
    let gpl = fs::read_to_string(folder.join("raft/COPYING")).unwrap();
    assert!(gpl.contains("GNU GENERAL PUBLIC LICENSE") && gpl.contains("Version 3, 29 June 2007"));
    let mit = fs::read_to_string(folder.join("seclists/LICENSE")).unwrap();
    assert!(mit.contains("MIT License") && mit.contains("Daniel Miessler"));
}

#[test]
fn every_borrowed_list_declares_its_own_license() {
    for list in third_party_lists() {
        declared_license(&format!("third-party/{list}"));
    }
    assert_eq!(
        declared_license("third-party/raft/raft-medium-directories.txt"),
        "GPL-3.0-or-later"
    );
    assert_eq!(
        declared_license("lists/combined/*.txt"),
        "GPL-3.0-or-later AND MIT"
    );
}

#[test]
fn the_combined_list_is_gpl_and_the_own_lists_are_mit() {
    assert_eq!(
        license_of("lists/combined/directories.txt"),
        "GPL-3.0-or-later AND MIT"
    );
    for list in [
        "lists/content/directories.txt",
        "lists/parameters/parameters.txt",
        "lists/frameworks/laravel.txt",
    ] {
        assert_eq!(license_of(list), "MIT", "{list}");
    }
}

#[test]
fn the_root_license_stays_mit_only() {
    let license = fs::read_to_string(repository_root().join("LICENSE")).unwrap();
    assert!(license.starts_with("MIT License"));
    assert!(!license.contains("GNU"));
}

fn files_under(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                files_under(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

fn source_files() -> Vec<PathBuf> {
    fs::read_dir(repository_root().join("crates"))
        .unwrap()
        .flat_map(|package| files_under(&package.unwrap().path().join("src")))
        .collect()
}

#[test]
fn the_binary_never_embeds_list_files() {
    for path in source_files() {
        let code = fs::read_to_string(&path).unwrap();
        for macro_name in ["include_str!", "include_bytes!", "include_dir!"] {
            assert!(
                !code.contains(macro_name),
                "{macro_name} em {}",
                path.display()
            );
        }
    }
}
