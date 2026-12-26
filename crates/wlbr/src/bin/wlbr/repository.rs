use std::path::{Path, PathBuf};

pub const SECTORS: &str = "vocabulary/sectors";
pub const SEEDS: &str = "vocabulary/seeds";
pub const CONTENT: &str = "lists/content";
pub const PARAMETERS: &str = "lists/parameters";
const FRAMEWORKS: &str = "lists/frameworks";
pub const COMBINED: &str = "lists/combined";
pub const LIST_FOLDERS: [&str; 6] = [SECTORS, SEEDS, CONTENT, PARAMETERS, FRAMEWORKS, COMBINED];

pub const DIRECTORIES_NAME: &str = "directories";
pub const PARAMETERS_NAME: &str = "parameters";
pub const LIST_EXTENSION: &str = "txt";

pub fn folder_path(folder: &str) -> PathBuf {
    Path::new(folder).components().collect()
}
