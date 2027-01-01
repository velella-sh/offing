//! Port of `src/usage/mentions.ts`.

use crate::port::detectors::package_support::{
    js_ordered_keys, replace_lone_surrogates, resolve_path,
};
use crate::port::node_file_system::NodeFileSystem;
use crate::port::paths::child_posix_path;
use crate::port::required::{CoreResult, JsError, js_string};
use crate::port::source_files::{MAXIMUM_FILE_BYTES, MemoryFileSystem, language_for};
use crate::types::ScanFileSystem;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

static EXTRA_FILES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\.(?:vue|svelte|astro)|^\.(?:eslintrc|babelrc|postcssrc|mocharc|swcrc))$")
        .expect("extra files regex")
});
static LOCK_FILES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^package-lock\.json|^npm-shrinkwrap\.json|^pnpm-lock\.yaml|\.lock)$")
        .expect("lock files regex")
});
static YAML_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.ya?ml$").expect("yaml file regex"));
const DECLARATIONS: [&str; 9] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
    "bundleDependencies",
    "bundledDependencies",
    "resolutions",
    "overrides",
    "pnpm",
];

fn declaration_key(key: &str) -> bool {
    DECLARATIONS.contains(&key)
}

fn stringify_manifest(manifest: &Value) -> String {
    match manifest {
        Value::Object(map) => {
            let mut text = String::from("{");
            for (index, key) in js_ordered_keys(map).into_iter().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                text.push_str(&serde_json::to_string(&key).unwrap_or_default());
                text.push(':');
                let value = map.get(&key).unwrap_or(&Value::Null);
                text.push_str(&serde_json::to_string(value).unwrap_or_default());
            }
            text.push('}');
            text
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn object_entries(value: &Value) -> Vec<(String, Value)> {
    match value {
        Value::Object(map) => js_ordered_keys(map)
            .into_iter()
            .filter_map(|key| map.get(&key).map(|value| (key, value.clone())))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(index, value)| (index.to_string(), value.clone()))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn usage_text(name: &str, contents: &str) -> CoreResult<String> {
    if name != "package.json" {
        return Ok(contents.to_owned());
    }
    let normalized = replace_lone_surrogates(contents);
    let parsed: Value = match serde_json::from_str(&normalized) {
        Ok(value) => value,
        Err(_) => return Ok(String::new()),
    };
    if !parsed.is_object() && !parsed.is_array() {
        return Ok(String::new());
    }
    let mut manifest = Map::new();
    for (key, value) in object_entries(&parsed) {
        if !declaration_key(&key) {
            manifest.insert(key, value);
        }
    }
    let scripts = match manifest.get("scripts").cloned() {
        Some(value @ (Value::Object(_) | Value::Array(_))) => object_entries(&value)
            .into_iter()
            .map(|(_, item)| item)
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let manifest_value = Value::Object(manifest);
    let mut text = stringify_manifest(&manifest_value);
    let parts: Vec<String> = scripts
        .iter()
        .map(|script| format!("\" {} \"", js_string(Some(script))))
        .collect();
    text.push('\n');
    text.push_str(&parts.join("\n"));
    Ok(text)
}

fn escape_regex(text: &str) -> String {
    let mut out = String::new();
    for character in text.chars() {
        if matches!(
            character,
            '.' | '*' | '+' | '?' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\'
        ) {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

pub fn mention_pattern(package_name: &str, file: &str) -> CoreResult<FancyRegex> {
    let name = escape_regex(package_name);
    let quoted = format!("[\"'`]{name}(?:[\"'`]|/)");
    let word = format!("(?<![A-Za-z0-9_@.-]){name}(?![A-Za-z0-9_.-])");
    let pattern = if file == "package.json" {
        format!("(?m){quoted}|^\" [^\\n]*{word}[^\\n]* \"$")
    } else if YAML_FILE.is_match(file) {
        word
    } else {
        quoted
    };
    FancyRegex::new(&pattern).map_err(|error| JsError::error(error.to_string()))
}

fn with_file_system<T>(
    file_system: Option<&Value>,
    run: impl FnOnce(&dyn ScanFileSystem) -> CoreResult<T>,
) -> CoreResult<T> {
    let node = NodeFileSystem::new();
    match file_system.and_then(MemoryFileSystem::from_value) {
        Some(memory) => run(&memory),
        None => run(&node),
    }
}

pub fn package_mentions_typed(
    root: &str,
    names: &[String],
    file_system: Option<&Value>,
) -> CoreResult<indexmap::IndexMap<String, Vec<Value>>> {
    let mut seen = std::collections::HashSet::new();
    let names: Vec<String> = names
        .iter()
        .filter(|name| seen.insert((*name).clone()))
        .cloned()
        .collect();
    let mut mentions: indexmap::IndexMap<String, Vec<Value>> = names
        .iter()
        .map(|name| (name.clone(), Vec::new()))
        .collect();
    with_file_system(file_system, |fs| {
        let mut patterns: std::collections::HashMap<(String, u8), FancyRegex> =
            std::collections::HashMap::new();
        let mut directories = vec![String::new()];
        while !names.is_empty() && !directories.is_empty() {
            let directory = directories.pop().unwrap_or_default();
            let absolute_directory = resolve_path(root, &[&directory]);
            let entries = fs.read_directory(&absolute_directory).unwrap_or_default();
            for entry in entries {
                let path = child_posix_path(&directory, &entry.name)?;
                if entry.is_directory {
                    if !ignored_name(&entry.name) {
                        directories.push(path);
                    }
                    continue;
                }
                let readable =
                    language_for(&entry.name)?.is_some() || EXTRA_FILES.is_match(&entry.name);
                if !entry.is_file || !readable || LOCK_FILES.is_match(&entry.name) {
                    continue;
                }
                let absolute = resolve_path(root, &[&path]);
                let size = fs
                    .size(&absolute)
                    .map_err(|error| JsError::error(error.to_string()))?;
                if size > MAXIMUM_FILE_BYTES {
                    continue;
                }
                let contents = fs
                    .read_text(&absolute)
                    .map_err(|error| JsError::error(error.to_string()))?;
                let text = usage_text(&entry.name, &contents)?;
                let mode = if entry.name == "package.json" {
                    1
                } else if YAML_FILE.is_match(&entry.name) {
                    2
                } else {
                    0
                };
                for name in &names {
                    let key = (name.clone(), mode);
                    let found = match patterns.get(&key) {
                        Some(pattern) => pattern.is_match(&text).unwrap_or(false),
                        None => {
                            let pattern = mention_pattern(name, &entry.name)?;
                            let found = pattern.is_match(&text).unwrap_or(false);
                            patterns.insert(key, pattern);
                            found
                        }
                    };
                    if found && let Some(list) = mentions.get_mut(name) {
                        list.push(json!({"location": {"path": path}}));
                    }
                }
            }
        }
        Ok(mentions)
    })
}

fn ignored_name(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | ".hg"
            | ".mypy_cache"
            | ".pytest_cache"
            | ".ruff_cache"
            | ".tox"
            | ".venv"
            | "build"
            | "coverage"
            | "dist"
            | "node_modules"
            | "target"
            | "venv"
    )
}

pub fn package_mentions(
    root: &str,
    names: &Value,
    file_system: Option<&Value>,
) -> CoreResult<Value> {
    let names: Vec<String> = match names {
        Value::Array(items) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Value::Object(map) => map.keys().cloned().collect(),
        _ => Vec::new(),
    };
    let mentions = package_mentions_typed(root, &names, file_system)?;
    let mut out = Map::new();
    for (name, found) in mentions {
        out.insert(name, Value::Array(found));
    }
    Ok(Value::Object(out))
}

pub fn usage_text_callback_29_71(binding: &Value) -> CoreResult<Value> {
    let section = binding
        .as_array()
        .and_then(|items| items.first())
        .and_then(Value::as_str)
        .unwrap_or("");
    Ok(Value::Bool(!declaration_key(section)))
}

pub fn usage_text_callback_32_56(script: &Value) -> CoreResult<Value> {
    Ok(Value::String(format!("\" {} \"", js_string(Some(script)))))
}

pub fn package_mentions_callback_60_62(name: &Value) -> CoreResult<Value> {
    Ok(json!([name.clone(), []]))
}

pub fn package_mentions_callback_64_94() -> CoreResult<Value> {
    Ok(Value::Array(Vec::new()))
}
