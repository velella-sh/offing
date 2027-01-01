//! Small filesystem walker shared by the infrastructure detectors.

use std::path::Path;

use crate::port::collation::locale_compare;

#[derive(Clone, Debug)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
    pub is_directory: bool,
    pub is_file: bool,
    pub is_symbolic_link: bool,
}

/// Read a directory with `readdir({ withFileTypes: true })` semantics, sorted by `localeCompare`.
pub fn read_entries(directory: &str) -> Vec<DirectoryEntry> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        let is_symbolic_link = file_type.is_symlink();
        let is_directory = file_type.is_dir();
        let is_file = file_type.is_file();
        result.push(DirectoryEntry {
            path: Path::new(directory)
                .join(&name)
                .to_string_lossy()
                .into_owned(),
            name,
            is_directory,
            is_file,
            is_symbolic_link,
        });
    }
    result.sort_by(|left, right| locale_compare(&left.name, &right.name));
    result
}

pub fn join_path(directory: &str, name: &str) -> String {
    Path::new(directory)
        .join(name)
        .to_string_lossy()
        .into_owned()
}

pub fn read_text(path: &str) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn stat_size(path: &str) -> Option<u64> {
    std::fs::metadata(path).ok().map(|metadata| metadata.len())
}
