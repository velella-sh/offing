//! Port of `src/workspaces.ts`.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::github_actions_matrix::{
    Node, NodeKind, Scalar, ScalarValue, follow, map_get, parse_document,
};
use crate::port::required::{CoreResult, JsError};

pub const MAXIMUM_WORKSPACE_DEPTH: usize = 8;
pub const MAXIMUM_WORKSPACES: usize = 500;
const MAXIMUM_DIRECTORIES_VISITED: usize = 20_000;

pub const SKIPPED_DIRECTORIES: &[&str] = &[
    ".git",
    ".hg",
    ".venv",
    "venv",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    "coverage",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    "fixtures",
    "__fixtures__",
    "testdata",
];

fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn js_str_compare(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn escape_glob_segment(segment: &str) -> String {
    let mut source = String::new();
    for character in segment.chars() {
        match character {
            '.' | '+' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\' => {
                source.push('\\');
                source.push(character);
            }
            '*' => source.push_str("[^/]*"),
            '?' => source.push_str("[^/]"),
            _ => source.push(character),
        }
    }
    source
}

/// A workspace glob as a matcher over a repository-relative POSIX directory path.
///
/// The TypeScript function returns a `RegExp`; this returns the equivalent compiled `regex::Regex`.
pub fn glob_to_reg_exp(pattern: &str) -> Regex {
    let trimmed = pattern.strip_prefix("./").unwrap_or(pattern);
    let trimmed = trimmed.trim_end_matches('/');
    let segments: Vec<&str> = trimmed.split('/').collect();
    let mut source = String::from("^");
    for (index, segment) in segments.iter().enumerate() {
        let last = index == segments.len() - 1;
        if *segment == "**" {
            source.push_str(if last { ".*" } else { "(?:[^/]+/)*" });
            continue;
        }
        source.push_str(&escape_glob_segment(segment));
        if !last {
            source.push('/');
        }
    }
    source.push('$');
    Regex::new(&source).expect("workspace glob regex")
}

fn io_error(error: std::io::Error) -> JsError {
    let code = match error.kind() {
        std::io::ErrorKind::NotFound => Some("ENOENT"),
        std::io::ErrorKind::IsADirectory => Some("EISDIR"),
        std::io::ErrorKind::PermissionDenied => Some("EACCES"),
        _ => None,
    };
    let mut converted = JsError::error(error.to_string());
    if let Some(code) = code {
        converted = converted.with_code(code);
    }
    converted
}

pub fn read_text(path: &str) -> CoreResult<Option<String>> {
    match std::fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => return Ok(None),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(error)),
    }
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::IsADirectory
                || error.raw_os_error() == Some(21) =>
        {
            Ok(None)
        }
        Err(error) => Err(io_error(error)),
    }
}

pub fn is_file(path: &str) -> CoreResult<bool> {
    Ok(std::fs::metadata(path)
        .map(|metadata| metadata.is_file())
        .unwrap_or(false))
}

pub fn strings(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(text) if !text.is_empty() => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn string_array_from_node(
    document: &crate::port::detectors::github_actions_matrix::Document,
    node: &Node,
) -> Vec<String> {
    let Some(node) = follow(document, Some(node)) else {
        return Vec::new();
    };
    let Some(items) = node.seq_items() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let resolved = follow(document, Some(item))?;
            match &resolved.kind {
                NodeKind::Scalar(Scalar {
                    value: ScalarValue::String(text),
                    ..
                }) if !text.is_empty() => Some(text.clone()),
                _ => None,
            }
        })
        .collect()
}

/// Reads workspace patterns from npm, pnpm and Lerna configuration text.
pub fn npm_workspace_patterns(
    manifest: Option<&str>,
    pnpm: Option<&str>,
    lerna: Option<&str>,
) -> Vec<String> {
    let mut patterns = Vec::new();
    if let Some(manifest) = manifest
        && let Ok(parsed) = serde_json::from_str::<Value>(manifest)
        && let Some(workspaces) = parsed.get("workspaces")
    {
        if workspaces.is_array() {
            patterns.extend(strings(workspaces));
        } else if workspaces.is_object()
            && let Some(packages) = workspaces.get("packages")
        {
            patterns.extend(strings(packages));
        }
    }
    if let Some(pnpm) = pnpm
        && let Some(document) = parse_document(pnpm)
        && document.contents.is_map()
        && let Some(packages) = map_get(&document.contents, "packages")
    {
        patterns.extend(string_array_from_node(&document, packages));
    }
    if let Some(lerna) = lerna
        && let Ok(parsed) = serde_json::from_str::<Value>(lerna)
        && let Some(packages) = parsed.get("packages")
    {
        patterns.extend(strings(packages));
    }
    patterns
}

fn join_path(root: &str, name: &str) -> String {
    Path::new(root).join(name).to_string_lossy().into_owned()
}

fn npm_patterns(root: &str) -> CoreResult<Vec<String>> {
    let manifest = read_text(&join_path(root, "package.json"))?;
    let pnpm = read_text(&join_path(root, "pnpm-workspace.yaml"))?;
    let lerna = read_text(&join_path(root, "lerna.json"))?;
    Ok(npm_workspace_patterns(
        manifest.as_deref(),
        pnpm.as_deref(),
        lerna.as_deref(),
    ))
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PythonPatterns {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
}

fn triple(chars: &[char], index: usize, character: char) -> bool {
    index + 2 < chars.len()
        && chars[index] == character
        && chars[index + 1] == character
        && chars[index + 2] == character
}

fn toml_statements(text: &str) -> Result<Vec<String>, ()> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let chars: Vec<char> = text.chars().collect();
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut depth: i32 = 0;
    let mut state = 0u8;
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        match state {
            0 => {
                if character == '#' {
                    index += 1;
                    while index < chars.len() && chars[index] != '\n' && chars[index] != '\r' {
                        index += 1;
                    }
                    continue;
                }
                if character == '"' {
                    if triple(&chars, index, '"') {
                        current.push_str("\"\"\"");
                        state = 3;
                        index += 3;
                    } else {
                        current.push('"');
                        state = 1;
                        index += 1;
                    }
                    continue;
                }
                if character == '\'' {
                    if triple(&chars, index, '\'') {
                        current.push_str("'''");
                        state = 4;
                        index += 3;
                    } else {
                        current.push('\'');
                        state = 2;
                        index += 1;
                    }
                    continue;
                }
                if character == '[' {
                    depth += 1;
                    current.push(character);
                    index += 1;
                    continue;
                }
                if character == ']' {
                    if depth <= 0 {
                        return Err(());
                    }
                    depth -= 1;
                    current.push(character);
                    index += 1;
                    continue;
                }
                if character == '\n' || character == '\r' {
                    if depth == 0 {
                        let statement = current.trim().to_owned();
                        if !statement.is_empty() {
                            statements.push(statement);
                        }
                        current.clear();
                    } else {
                        current.push(' ');
                    }
                    index += 1;
                    continue;
                }
                current.push(character);
                index += 1;
            }
            1 => {
                current.push(character);
                index += 1;
                if character == '\\' {
                    if index < chars.len() {
                        current.push(chars[index]);
                        index += 1;
                    }
                } else if character == '"' {
                    state = 0;
                } else if character == '\n' || character == '\r' {
                    return Err(());
                }
            }
            2 => {
                current.push(character);
                index += 1;
                if character == '\'' {
                    state = 0;
                } else if character == '\n' || character == '\r' {
                    return Err(());
                }
            }
            3 => {
                if triple(&chars, index, '"') {
                    current.push_str("\"\"\"");
                    index += 3;
                    state = 0;
                } else {
                    current.push(character);
                    index += 1;
                }
            }
            4 => {
                if triple(&chars, index, '\'') {
                    current.push_str("'''");
                    index += 3;
                    state = 0;
                } else {
                    current.push(character);
                    index += 1;
                }
            }
            _ => return Err(()),
        }
    }
    if state != 0 || depth != 0 {
        return Err(());
    }
    let statement = current.trim().to_owned();
    if !statement.is_empty() {
        statements.push(statement);
    }
    Ok(statements)
}

fn parse_toml_header(inner: &str) -> Result<Vec<String>, ()> {
    let mut segments = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = inner.chars().peekable();
    while let Some(character) = chars.next() {
        if let Some(active) = quote {
            if active == '"' && character == '\\' {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
                continue;
            }
            if character == active {
                quote = None;
            } else {
                current.push(character);
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        } else if character == '.' {
            segments.push(current.trim().to_owned());
            current.clear();
        } else {
            current.push(character);
        }
    }
    if quote.is_some() {
        return Err(());
    }
    segments.push(current.trim().to_owned());
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err(());
    }
    Ok(segments)
}

fn find_toml_eq(text: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut chars = text.char_indices().peekable();
    while let Some((index, character)) = chars.next() {
        if let Some(active) = quote {
            if active == '"' && character == '\\' {
                chars.next();
            } else if character == active {
                quote = None;
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        } else if character == '=' {
            return Some(index);
        }
    }
    None
}

fn parse_toml_string_array(value: &str) -> Result<Vec<String>, ()> {
    let trimmed = value.trim();
    if !trimmed.starts_with('[') {
        return Ok(Vec::new());
    }
    if !trimmed.ends_with(']') || trimmed.len() < 2 {
        return Err(());
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let chars: Vec<char> = inner.chars().collect();
    let mut result = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        while index < chars.len() && (chars[index].is_whitespace() || chars[index] == ',') {
            index += 1;
        }
        if index >= chars.len() {
            break;
        }
        let character = chars[index];
        if character == '"' {
            index += 1;
            let mut out = String::new();
            let mut closed = false;
            while index < chars.len() {
                let current = chars[index];
                if current == '"' {
                    index += 1;
                    closed = true;
                    break;
                }
                if current == '\\' {
                    index += 1;
                    if index >= chars.len() {
                        return Err(());
                    }
                    let escaped = chars[index];
                    index += 1;
                    match escaped {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'u' | 'U' => {
                            let length = if escaped == 'u' { 4 } else { 8 };
                            if index + length > chars.len() {
                                return Err(());
                            }
                            let hex: String = chars[index..index + length].iter().collect();
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| ())?;
                            out.push(char::from_u32(code).ok_or(())?);
                            index += length;
                        }
                        other => out.push(other),
                    }
                    continue;
                }
                if current == '\n' || current == '\r' {
                    return Err(());
                }
                out.push(current);
                index += 1;
            }
            if !closed {
                return Err(());
            }
            while index < chars.len() && chars[index].is_whitespace() {
                index += 1;
            }
            if index < chars.len() && chars[index] != ',' {
                return Err(());
            }
            result.push(out);
        } else if character == '\'' {
            index += 1;
            let mut out = String::new();
            let mut closed = false;
            while index < chars.len() {
                let current = chars[index];
                if current == '\'' {
                    index += 1;
                    closed = true;
                    break;
                }
                if current == '\n' || current == '\r' {
                    return Err(());
                }
                out.push(current);
                index += 1;
            }
            if !closed {
                return Err(());
            }
            while index < chars.len() && chars[index].is_whitespace() {
                index += 1;
            }
            if index < chars.len() && chars[index] != ',' {
                return Err(());
            }
            result.push(out);
        } else {
            let mut depth = 0i32;
            let mut quote: Option<char> = None;
            while index < chars.len() {
                let current = chars[index];
                if let Some(active) = quote {
                    if active == '"' && current == '\\' {
                        index += 2;
                        continue;
                    }
                    if current == active {
                        quote = None;
                    }
                    index += 1;
                    continue;
                }
                match current {
                    '"' | '\'' => {
                        quote = Some(current);
                        index += 1;
                    }
                    '[' | '{' => {
                        depth += 1;
                        index += 1;
                    }
                    ']' | '}' => {
                        if depth == 0 {
                            return Err(());
                        }
                        depth -= 1;
                        index += 1;
                    }
                    ',' if depth == 0 => {
                        index += 1;
                        break;
                    }
                    _ => index += 1,
                }
            }
            if quote.is_some() || depth != 0 {
                return Err(());
            }
        }
    }
    Ok(result)
}

fn parse_python_patterns(pyproject: &str) -> PythonPatterns {
    let Ok(statements) = toml_statements(pyproject) else {
        return PythonPatterns::default();
    };
    let mut patterns = PythonPatterns::default();
    let mut table: Vec<String> = Vec::new();
    for statement in statements {
        let text = statement.trim();
        if text.is_empty() {
            continue;
        }
        if text.starts_with('[') {
            let inner = if let Some(stripped) = text.strip_prefix("[[") {
                match stripped.strip_suffix("]]") {
                    Some(inner) => inner,
                    None => return PythonPatterns::default(),
                }
            } else {
                match text
                    .strip_prefix('[')
                    .and_then(|stripped| stripped.strip_suffix(']'))
                {
                    Some(inner) => inner,
                    None => return PythonPatterns::default(),
                }
            };
            match parse_toml_header(inner) {
                Ok(parts) => table = parts,
                Err(_) => return PythonPatterns::default(),
            }
            continue;
        }
        let Some(eq) = find_toml_eq(text) else {
            return PythonPatterns::default();
        };
        let key = text[..eq].trim();
        let value = text[eq + 1..].trim();
        if key.is_empty() || value.is_empty() {
            return PythonPatterns::default();
        }
        let Ok(key_parts) = parse_toml_header(key) else {
            return PythonPatterns::default();
        };
        let mut full = table.clone();
        full.extend(key_parts);
        let Some(name) = full.last().cloned() else {
            return PythonPatterns::default();
        };
        if full.len() == 4 && full[0] == "tool" && full[1] == "uv" && full[2] == "workspace" {
            if name == "members" {
                let Ok(items) = parse_toml_string_array(value) else {
                    return PythonPatterns::default();
                };
                patterns.include = items.into_iter().filter(|item| !item.is_empty()).collect();
            } else if name == "exclude" {
                let Ok(items) = parse_toml_string_array(value) else {
                    return PythonPatterns::default();
                };
                patterns.exclude = items.into_iter().filter(|item| !item.is_empty()).collect();
            }
        }
    }
    patterns
}

fn python_patterns(root: &str) -> CoreResult<PythonPatterns> {
    let Some(pyproject) = read_text(&join_path(root, "pyproject.toml"))? else {
        return Ok(PythonPatterns::default());
    };
    Ok(parse_python_patterns(&pyproject))
}

/// Whether a single path segment glob (`*`, `?`, or literals) matches `actual`.
pub fn segment_matches(expected: &str, actual: &str) -> bool {
    if expected == actual {
        return true;
    }
    if !expected.contains('*') && !expected.contains('?') {
        return false;
    }
    let source = format!("^{}$", escape_glob_segment(expected));
    Regex::new(&source).is_ok_and(|regex| regex.is_match(actual))
}

/// Whether `pattern` could match any repository-relative path strictly deeper than `relative`.
pub fn pattern_may_match_deeper(pattern: &str, relative: &str) -> bool {
    let relative_segments: Vec<&str> = if relative.is_empty() {
        Vec::new()
    } else {
        relative.split('/').collect()
    };
    let trimmed = pattern.strip_prefix("./").unwrap_or(pattern);
    let trimmed = trimmed.trim_end_matches('/');
    let pattern_segments: Vec<&str> = trimmed.split('/').collect();
    let double_star = pattern_segments.iter().position(|segment| *segment == "**");
    if double_star.is_none() && relative_segments.len() >= pattern_segments.len() {
        return false;
    }
    for (index, actual) in relative_segments.iter().enumerate() {
        if double_star.is_some_and(|position| index >= position) {
            return true;
        }
        let Some(expected) = pattern_segments.get(index) else {
            return false;
        };
        if *expected == "**" {
            return true;
        }
        if !segment_matches(expected, actual) {
            return false;
        }
    }
    if double_star.is_some() {
        return true;
    }
    relative_segments.len() < pattern_segments.len()
}

/// Whether any include glob could still match a path deeper than `relative`.
pub fn may_match_deeper(include: &[String], relative: &str) -> bool {
    include
        .iter()
        .any(|pattern| pattern_may_match_deeper(pattern, relative))
}

pub fn walk_bound_reached(depth: usize, visited: usize, found: usize) -> bool {
    depth > MAXIMUM_WORKSPACE_DEPTH
        || visited >= MAXIMUM_DIRECTORIES_VISITED
        || found >= MAXIMUM_WORKSPACES
}

pub fn is_included_path(path: &str, included: &[Regex], excluded: &[Regex]) -> bool {
    included.iter().any(|pattern| pattern.is_match(path))
        && !excluded.iter().any(|pattern| pattern.is_match(path))
}

fn has_marker_file_internal(absolute: &Path, markers: &[String]) -> bool {
    markers.iter().any(|marker| {
        std::fs::metadata(absolute.join(marker))
            .map(|metadata| metadata.is_file())
            .unwrap_or(false)
    })
}

pub fn has_marker_file(absolute: &str, markers: &[String]) -> CoreResult<bool> {
    Ok(has_marker_file_internal(Path::new(absolute), markers))
}

struct DirectoryWalker<'a> {
    markers: &'a [String],
    include: &'a [String],
    included: Vec<Regex>,
    excluded: Vec<Regex>,
    found: Vec<String>,
    visited: usize,
}

impl DirectoryWalker<'_> {
    fn walk(&mut self, directory: &Path, relative: &str, depth: usize) {
        if walk_bound_reached(depth, self.visited, self.found.len()) {
            return;
        }
        let Ok(read_dir) = std::fs::read_dir(directory) else {
            return;
        };
        let mut entries: Vec<(String, std::fs::DirEntry)> = read_dir
            .filter_map(Result::ok)
            .map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry))
            .collect();
        entries.sort_by(|left, right| js_str_compare(&left.0, &right.0));
        for (name, entry) in entries {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !(file_type.is_dir()
                && !file_type.is_symlink()
                && !SKIPPED_DIRECTORIES.contains(&name.as_str())
                && !name.starts_with('.'))
            {
                continue;
            }
            self.visited += 1;
            let path = if relative.is_empty() {
                name.clone()
            } else {
                format!("{relative}/{name}")
            };
            let absolute = directory.join(&name);
            if is_included_path(&path, &self.included, &self.excluded)
                && has_marker_file_internal(&absolute, self.markers)
            {
                self.found.push(path.clone());
            }
            if may_match_deeper(self.include, &path) {
                self.walk(&absolute, &path, depth + 1);
            }
        }
    }
}

/// Directories under `root` that match the globs and hold one of the marker files, sorted, root excluded.
pub fn find_directories(
    root: &str,
    markers: &[String],
    include: &[String],
    exclude: &[String],
) -> CoreResult<Vec<String>> {
    let included: Vec<Regex> = include
        .iter()
        .map(|pattern| glob_to_reg_exp(pattern))
        .collect();
    let excluded: Vec<Regex> = exclude
        .iter()
        .map(|pattern| glob_to_reg_exp(pattern))
        .collect();
    if included.is_empty() {
        return Ok(Vec::new());
    }
    let root_path =
        std::path::absolute(PathBuf::from(root)).unwrap_or_else(|_| PathBuf::from(root));
    let mut walker = DirectoryWalker {
        markers,
        include,
        included,
        excluded,
        found: Vec::new(),
        visited: 0,
    };
    walker.walk(&root_path, "", 1);
    walker
        .found
        .sort_by(|left, right| js_str_compare(left, right));
    Ok(walker.found)
}

/// Workspace package directories (relative, POSIX, sorted, root excluded) that contain a package.json.
pub fn discover_npm_workspaces(root: &str) -> CoreResult<Vec<String>> {
    let patterns = npm_patterns(root)?;
    let include: Vec<String> = patterns
        .iter()
        .filter(|pattern| !pattern.starts_with('!'))
        .cloned()
        .collect();
    let exclude: Vec<String> = patterns
        .iter()
        .filter(|pattern| pattern.starts_with('!'))
        .map(|pattern| pattern[1..].to_owned())
        .collect();
    find_directories(root, &["package.json".to_owned()], &include, &exclude)
}

/// uv workspace member directories (relative, POSIX, sorted, root excluded) that contain a pyproject.toml.
pub fn discover_python_workspaces(root: &str) -> CoreResult<Vec<String>> {
    let patterns = python_patterns(root)?;
    find_directories(
        root,
        &["pyproject.toml".to_owned()],
        &patterns.include,
        &patterns.exclude,
    )
}

pub fn usages_owned_by_owner(path: &str, project_directories: &[String]) -> String {
    let mut best = String::new();
    for candidate in project_directories {
        if !candidate.is_empty()
            && (path == candidate
                || path
                    .strip_prefix(candidate)
                    .is_some_and(|rest| rest.starts_with('/')))
            && js_len(candidate) > js_len(&best)
        {
            best = candidate.clone();
        }
    }
    best
}

/// The usages that belong to one project directory: those under `directory` and not under a deeper project directory.
pub fn usages_owned_by(
    usages: &[Value],
    directory: &str,
    project_directories: &[String],
) -> Vec<Value> {
    usages
        .iter()
        .filter(|usage| {
            let Some(path) = usage
                .get("location")
                .and_then(|location| location.get("path"))
                .and_then(Value::as_str)
            else {
                return false;
            };
            usages_owned_by_owner(path, project_directories) == directory
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temporary_root(label: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("offing-workspaces-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write(root: &Path, path: &str, contents: &str) {
        let full = root.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, contents).unwrap();
    }

    #[test]
    fn globs_stay_in_segments_and_cross_with_double_star() {
        let matches = |pattern: &str, path: &str| glob_to_reg_exp(pattern).is_match(path);
        assert!(matches("packages/*", "packages/a"));
        assert!(!matches("packages/*", "packages/a/b"));
        assert!(matches("packages/**", "packages/a/b"));
        assert!(matches("**/pkg", "a/b/pkg"));
        assert!(matches("**/pkg", "pkg"));
        assert!(matches("apps/?", "apps/a"));
        assert!(!matches("apps/?", "apps/ab"));
        assert!(matches("./packages/*/", "packages/a"));
        assert!(!matches("a.b", "aXb"));
        assert!(pattern_may_match_deeper("packages/*", "packages"));
        assert!(!pattern_may_match_deeper("packages/*", "packages/a"));
        assert!(pattern_may_match_deeper("**", "anything"));
    }

    #[test]
    fn reads_npm_yarn_pnpm_lerna_and_rejects_malformed_text() {
        let manifest = r#"{"name":"x","workspaces":["packages/*","apps/**"]}"#;
        assert_eq!(
            npm_workspace_patterns(Some(manifest), None, None),
            ["packages/*", "apps/**"]
        );
        let yarn = r#"{"workspaces":{"packages":["packages/*"]}}"#;
        assert_eq!(
            npm_workspace_patterns(Some(yarn), None, None),
            ["packages/*"]
        );
        let pnpm = "packages:\n  - 'packages/*'\n  - '!packages/b'\n";
        assert_eq!(
            npm_workspace_patterns(None, Some(pnpm), None),
            ["packages/*", "!packages/b"]
        );
        assert_eq!(
            npm_workspace_patterns(None, Some("packages: [some\n  workspace/*]\n"), None),
            ["some workspace/*"]
        );
        let lerna = r#"{"packages":["packages/*"]}"#;
        assert_eq!(
            npm_workspace_patterns(None, None, Some(lerna)),
            ["packages/*"]
        );
        assert!(npm_workspace_patterns(Some("{ not json"), None, None).is_empty());
        assert!(npm_workspace_patterns(None, Some("packages: [unclosed"), None).is_empty());
        assert!(
            npm_workspace_patterns(Some(r#"{"workspaces":"packages/*"}"#), None, None).is_empty()
        );
    }

    #[test]
    fn reads_python_patterns_from_bom_and_dotted_keys() {
        let bom = "\u{feff}[tool.uv.workspace]\nmembers = [\"libs/*\"]\n";
        assert_eq!(
            parse_python_patterns(bom),
            PythonPatterns {
                include: vec!["libs/*".into()],
                exclude: vec![]
            }
        );
        let dotted = "[tool]\nuv.workspace.members = [\"libs/*\"]\n";
        assert_eq!(
            parse_python_patterns(dotted),
            PythonPatterns {
                include: vec!["libs/*".into()],
                exclude: vec![]
            }
        );
        let root_dotted = "tool.uv.workspace.members = [\"libs/*\"]\n";
        assert_eq!(
            parse_python_patterns(root_dotted),
            PythonPatterns {
                include: vec!["libs/*".into()],
                exclude: vec![]
            }
        );
    }

    #[test]
    fn discovers_workspaces_with_exclusions_depth_and_skipped_directories() {
        let root = temporary_root("discover");
        write(
            &root,
            "package.json",
            r#"{"workspaces":["packages/*","apps/**"]}"#,
        );
        write(&root, "packages/a/package.json", "{}");
        write(&root, "packages/b/package.json", "{}");
        write(&root, "packages/b/nested/package.json", "{}");
        write(&root, "apps/web/package.json", "{}");
        write(&root, "apps/web/deep/tool/package.json", "{}");
        write(&root, "node_modules/dep/package.json", "{}");
        write(&root, "packages/node_modules/dep/package.json", "{}");
        assert_eq!(
            discover_npm_workspaces(root.to_str().unwrap()).unwrap(),
            ["apps/web", "apps/web/deep/tool", "packages/a", "packages/b"]
        );
        let pnpm = temporary_root("pnpm");
        write(&pnpm, "package.json", r#"{"name":"x"}"#);
        write(
            &pnpm,
            "pnpm-workspace.yaml",
            "packages:\n  - 'packages/*'\n  - '!packages/b'\n",
        );
        write(&pnpm, "packages/a/package.json", "{}");
        write(&pnpm, "packages/b/package.json", "{}");
        assert_eq!(
            discover_npm_workspaces(pnpm.to_str().unwrap()).unwrap(),
            ["packages/a"]
        );

        let bound = temporary_root("bound");
        write(&bound, "package.json", r#"{"workspaces":["**"]}"#);
        let allowed: Vec<String> = (0..MAXIMUM_WORKSPACE_DEPTH)
            .map(|index| ((b'a' + index as u8) as char).to_string())
            .collect();
        let allowed = allowed.join("/");
        write(&bound, &format!("{allowed}/package.json"), "{}");
        write(&bound, &format!("{allowed}/i/package.json"), "{}");
        write(&bound, "node_modules/dep/package.json", "{}");
        write(&bound, ".hidden/tool/package.json", "{}");
        assert_eq!(
            discover_npm_workspaces(bound.to_str().unwrap()).unwrap(),
            [allowed]
        );
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(pnpm);
        let _ = fs::remove_dir_all(bound);
    }

    #[test]
    fn reads_uv_python_workspace_members_and_excludes() {
        let root = temporary_root("python");
        write(
            &root,
            "pyproject.toml",
            "[project]\nname = \"root\"\n\n[tool.uv.workspace]\nmembers = [\"libs/*\"]\nexclude = [\"libs/old\"]\n",
        );
        write(
            &root,
            "libs/core/pyproject.toml",
            "[project]\nname = \"core\"\n",
        );
        write(
            &root,
            "libs/old/pyproject.toml",
            "[project]\nname = \"old\"\n",
        );
        write(&root, "libs/readme/README.md", "x");
        assert_eq!(
            discover_python_workspaces(root.to_str().unwrap()).unwrap(),
            ["libs/core"]
        );
        let broken = temporary_root("python-broken");
        write(&broken, "pyproject.toml", "not = [valid toml");
        assert!(
            discover_python_workspaces(broken.to_str().unwrap())
                .unwrap()
                .is_empty()
        );
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(broken);
    }

    #[test]
    fn usages_belong_to_the_deepest_project_directory() {
        let usages: Vec<Value> = [
            "a.js",
            "packages/a/x.js",
            "packages/a/sub/y.js",
            "packages/ab/z.js",
            "packages/b/w.js",
        ]
        .into_iter()
        .map(|path| serde_json::json!({"location": {"path": path}}))
        .collect();
        let projects: Vec<String> = ["", "packages/a", "packages/a/sub", "packages/b"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let owned = |directory: &str| -> Vec<String> {
            usages_owned_by(&usages, directory, &projects)
                .iter()
                .map(|usage| usage["location"]["path"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(owned(""), ["a.js", "packages/ab/z.js"]);
        assert_eq!(owned("packages/a"), ["packages/a/x.js"]);
        assert_eq!(owned("packages/a/sub"), ["packages/a/sub/y.js"]);
        assert_eq!(owned("packages/b"), ["packages/b/w.js"]);
    }
}
