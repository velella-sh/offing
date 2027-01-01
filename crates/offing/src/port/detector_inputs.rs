//! Port of `src/detector-inputs.ts`.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

use fancy_regex::Regex;

use crate::port::required::{CoreResult, JsError};
use crate::types::DetectorInputs;

fn wildcard(pattern: &str) -> CoreResult<Regex> {
    static CACHE: LazyLock<Mutex<HashMap<String, Regex>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    if let Some(compiled) = CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(pattern)
        .cloned()
    {
        return Ok(compiled);
    }
    let mut source = String::new();
    for character in pattern.chars() {
        if matches!(
            character,
            '.' | '+' | '?' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\'
        ) {
            source.push('\\');
        }
        if character == '*' {
            source.push_str(".*");
        } else {
            source.push(character);
        }
    }
    let compiled = Regex::new(&format!("(?i)^{source}$"))
        .map_err(|error| JsError::syntax_error(format!("invalid wildcard: {error}")))?;
    CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(pattern.to_owned(), compiled.clone());
    Ok(compiled)
}

/// Drops trailing `/` characters in linear time.
pub fn trim_trailing_slashes(value: &str) -> String {
    let trimmed = value.trim_end_matches('/');
    trimmed.to_owned()
}

/// Lowercased extensions derived once for input declarations.
fn extensions(inputs: &DetectorInputs) -> Vec<String> {
    inputs
        .extensions
        .iter()
        .flatten()
        .chain(inputs.source_extensions.iter().flatten())
        .map(|extension| extension.to_lowercase())
        .collect()
}

fn directory_prefixes(inputs: &DetectorInputs) -> Vec<String> {
    inputs
        .directories
        .iter()
        .flatten()
        .map(|directory| format!("{}/", trim_trailing_slashes(directory)))
        .collect()
}

/// Whether `path` is a file `inputs` declares.
pub fn declares_input(inputs: &DetectorInputs, path: &str) -> CoreResult<bool> {
    let normalized = path.replace('\\', "/");
    let normalized = normalized.strip_prefix("./").unwrap_or(&normalized);
    let base = normalized
        .rsplit_once('/')
        .map_or(normalized, |(_, base)| base)
        .to_lowercase();
    for pattern in inputs.file_names.iter().flatten() {
        if wildcard(pattern)?
            .is_match(&base)
            .map_err(|error| JsError::error(error.to_string()))?
        {
            return Ok(true);
        }
    }
    if extensions(inputs)
        .iter()
        .any(|extension| base.ends_with(extension))
    {
        return Ok(true);
    }
    Ok(directory_prefixes(inputs)
        .iter()
        .any(|prefix| normalized.starts_with(prefix) || normalized.contains(&format!("/{prefix}"))))
}

/// Git's case-insensitive bracket expression for ASCII letters.
pub fn git_case_pattern(text: &str) -> String {
    let mut pattern = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_ascii_alphabetic() {
            pattern.push('[');
            pattern.push(character.to_ascii_lowercase());
            pattern.push(character.to_ascii_uppercase());
            pattern.push(']');
        } else {
            pattern.push(character);
        }
    }
    pattern
}

/// Non-cone Git sparse checkout patterns for a set of detector input declarations.
pub fn detector_sparse_patterns(declarations: &[DetectorInputs]) -> CoreResult<Vec<String>> {
    let mut patterns = HashSet::new();
    for inputs in declarations {
        for name in inputs.file_names.iter().flatten() {
            patterns.insert(git_case_pattern(name));
        }
        for extension in inputs
            .extensions
            .iter()
            .flatten()
            .chain(inputs.source_extensions.iter().flatten())
        {
            patterns.insert(format!("*{}", git_case_pattern(extension)));
        }
        for directory in inputs.directories.iter().flatten() {
            patterns.insert(format!("{}/", trim_trailing_slashes(directory)));
        }
    }
    let mut sorted: Vec<String> = patterns.into_iter().collect();
    sorted.sort();
    Ok(sorted)
}
