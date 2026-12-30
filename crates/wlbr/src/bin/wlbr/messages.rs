use std::path::Path;

pub fn describe_opening(folder: &Path) -> String {
    format!("abrindo a pasta {}", folder.display())
}

pub fn describe_searching(path: &Path) -> String {
    format!("procurando {}", path.display())
}

pub fn describe_reading(path: &Path) -> String {
    format!("lendo {}", path.display())
}
