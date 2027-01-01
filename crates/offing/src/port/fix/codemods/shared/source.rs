//! Port of `src/fix/codemods/shared/source.ts` plus POSIX path helpers.

use crate::port::usage::tree_sitter::{Grammar, grammar_for};
use crate::types::SourceLanguage;

/// The refusal every codemod reports when a finding's path escapes the repository.
pub const OUTSIDE_REPOSITORY: &str = "The path resolves outside the repository.";

/// Node's `path.posix.basename`.
pub fn basename(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.is_empty() {
            String::new()
        } else {
            "/".to_owned()
        };
    }
    match trimmed.rfind('/') {
        Some(index) => trimmed[index + 1..].to_owned(),
        None => trimmed.to_owned(),
    }
}

/// Node's `path.posix.dirname`.
pub fn dirname(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return ".".to_owned();
    }
    match trimmed.rfind('/') {
        Some(0) => "/".to_owned(),
        Some(index) => trimmed[..index].to_owned(),
        None => ".".to_owned(),
    }
}

/// Node's `path.posix.join`.
pub fn join_posix(parts: &[&str]) -> String {
    let joined = parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    if joined.is_empty() {
        return ".".to_owned();
    }
    normalize_posix(&joined)
}

fn normalize_posix(path: &str) -> String {
    #[cfg(windows)]
    let cleaned = path.replace('\\', "/");
    #[cfg(windows)]
    let path = cleaned.as_str();
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if let Some(last) = parts.last()
                    && *last != ".."
                {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_owned()
    } else {
        joined
    }
}

fn windows_drive_path(path: &str) -> bool {
    #[cfg(windows)]
    {
        let bytes = path.as_bytes();
        bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\')
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

fn path_is_absolute(path: &str) -> bool {
    path.starts_with('/') || windows_drive_path(path)
}

fn current_dir_path() -> String {
    std::env::current_dir()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "/".to_owned())
}

/// Node's `path.resolve` for POSIX paths, plus Windows drive-root support for filesystem calls.
pub fn resolve_posix(base: &str, path: &str) -> String {
    if path_is_absolute(path) {
        return normalize_posix(path);
    }
    let cwd = if base.is_empty() {
        current_dir_path()
    } else if path_is_absolute(base) {
        normalize_posix(base)
    } else {
        normalize_posix(&format!("{}/{}", current_dir_path(), base))
    };
    normalize_posix(&format!("{cwd}/{path}"))
}

/// Node's `path.posix.relative`.
pub fn relative_posix(from: &str, to: &str) -> String {
    let from = if path_is_absolute(from) {
        normalize_posix(from)
    } else {
        resolve_posix("", from)
    };
    let to = if path_is_absolute(to) {
        normalize_posix(to)
    } else {
        resolve_posix("", to)
    };
    if from == to {
        return String::new();
    }
    let from_absolute = from.starts_with('/');
    let to_absolute = to.starts_with('/');
    if from_absolute != to_absolute {
        return to;
    }
    let from_parts: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    let to_parts: Vec<&str> = to.split('/').filter(|part| !part.is_empty()).collect();
    let mut common = 0usize;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut result: Vec<&str> = Vec::new();
    result.extend(std::iter::repeat_n("..", from_parts.len() - common));
    result.extend(&to_parts[common..]);
    result.join("/")
}

/// The absolute path of `path` when it stays inside `root`, or `None` when it escapes the repository.
pub fn inside_repository(root: &str, path: &str) -> Option<String> {
    let root = resolve_posix("", root);
    let absolute = resolve_posix(&root, path);
    let inside = relative_posix(&root, &absolute);
    if inside.starts_with("..") || inside.starts_with('/') {
        None
    } else {
        Some(absolute)
    }
}

/// Reads a repository file without requiring a trailing newline; `noun` names it in the refusal.
pub fn read_repository_text(root: &str, path: &str, noun: &str) -> Result<String, String> {
    let Some(absolute) = inside_repository(root, path) else {
        return Err(OUTSIDE_REPOSITORY.to_owned());
    };
    match std::fs::read(&absolute) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(_) => Err(format!("The {noun} could not be read.")),
    }
}

/// Why a file the codemod rewrites byte-for-byte cannot be edited, or `None` when it ends with a newline.
pub fn newline_reason(text: &str, noun: &str) -> Option<String> {
    (!text.ends_with('\n')).then(|| format!("The {noun} does not end with a newline."))
}

/// Reads a repository file that is inside the repository, readable, and newline-terminated.
pub fn read_repository_file(root: &str, path: &str, noun: &str) -> Result<String, String> {
    let text = read_repository_text(root, path, noun)?;
    match newline_reason(&text, noun) {
        Some(reason) => Err(reason),
        None => Ok(text),
    }
}

/// Reads a repository file after checking that a known grammar can parse it.
pub fn read_parseable_file(
    root: &str,
    path: &str,
    language: SourceLanguage,
) -> Result<(String, Grammar), String> {
    let text = read_repository_file(root, path, "source file")?;
    match grammar_for(&language, path) {
        Ok(Some(grammar)) => Ok((text, grammar)),
        _ => Err("No parser covers this source language.".to_owned()),
    }
}

/// The UTF-16 offset of a one-based line and column, or -1 when it is past the end of the source.
pub fn offset_of(source: &str, line: f64, column: f64) -> isize {
    let units: Vec<u16> = source.encode_utf16().collect();
    let line = line as i64;
    let column = column as i64;
    let mut start = 0usize;
    let mut current = 1i64;
    while current < line {
        let Some(next) = units[start..]
            .iter()
            .position(|unit| *unit == b'\n' as u16)
            .map(|index| start + index)
        else {
            return -1;
        };
        start = next + 1;
        current += 1;
    }
    if column < 1 {
        return -1;
    }
    let offset = start as i64 + column - 1;
    if offset < 0 || offset as usize > units.len() {
        -1
    } else {
        offset as isize
    }
}

/// The one-based line and column of a UTF-16 offset.
pub fn locate(source: &str, offset: usize) -> (f64, f64) {
    let units: Vec<u16> = source.encode_utf16().collect();
    let mut line = 1usize;
    let mut start = 0usize;
    let limit = offset.min(units.len());
    for (index, unit) in units.iter().enumerate().take(limit) {
        if *unit == b'\n' as u16 {
            line += 1;
            start = index + 1;
        }
    }
    (line as f64, (offset as i64 - start as i64 + 1) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_and_relativizes_posix_paths() {
        assert_eq!(resolve_posix("/repo", "a/../b.py"), "/repo/b.py");
        assert_eq!(relative_posix("/repo", "/repo/a/b.py"), "a/b.py");
        assert_eq!(relative_posix("/repo/a", "/repo/b/c"), "../b/c");
        let absolute = resolve_posix("", "repo/a/b.py");
        assert_eq!(relative_posix("repo", &absolute), "a/b.py");
        assert_eq!(relative_posix("repo/a", "repo/a/b.py"), "b.py");
        assert_eq!(inside_repository("/repo", "../x"), None);
        assert_eq!(
            inside_repository("/repo", "a.py").as_deref(),
            Some("/repo/a.py")
        );
        assert_eq!(basename("a/b/"), "b");
        assert_eq!(dirname("a.py"), ".");
        assert_eq!(join_posix(&[".", "x"]), "x");
    }

    #[test]
    fn offsets_use_utf16_units() {
        let source = "a😀b\ncd\n";
        assert_eq!(offset_of(source, 1.0, 4.0), 3);
        assert_eq!(offset_of(source, 2.0, 2.0), 6);
        assert_eq!(locate(source, 6), (2.0, 2.0));
        assert_eq!(offset_of(source, 9.0, 1.0), -1);
    }
}
