use std::path::{Path, PathBuf};

use wlbr_lists::verify::ListKind;

pub const SECTORS: &str = "vocabulary/sectors";
pub const SEEDS: &str = "vocabulary/seeds";
pub const CONTENT: &str = "lists/content";
pub const PARAMETERS: &str = "lists/parameters";
const FRAMEWORKS: &str = "lists/frameworks";
pub const COMBINED: &str = "lists/combined";
pub const LIST_FOLDERS: [(&str, ListKind); 6] = [
    (SECTORS, ListKind::Vocabulary),
    (SEEDS, ListKind::Vocabulary),
    (CONTENT, ListKind::Ready),
    (PARAMETERS, ListKind::Ready),
    (FRAMEWORKS, ListKind::Ready),
    (COMBINED, ListKind::Combined),
];

pub const DIRECTORIES_NAME: &str = "directories";
pub const PARAMETERS_NAME: &str = "parameters";
pub const LIST_EXTENSION: &str = "txt";

pub fn native_path(path: &str) -> PathBuf {
    Path::new(path).components().collect()
}
