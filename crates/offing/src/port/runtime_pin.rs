//! Port of `src/runtime-pin.ts`.

use crate::port::required::{CoreResult, js_trim};
use crate::port::version_files::mise::{MISE_FILES, parse_mise_pins};
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use crate::types::ReplacementRequirements;
use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::path::Path;

pub fn read_optional(path: &str) -> CoreResult<Option<String>> {
    Ok(std::fs::read_to_string(path).ok())
}

fn join(root: &str, name: &str) -> String {
    Path::new(root).join(name).to_string_lossy().into_owned()
}

fn parse_version(parts: Option<&str>) -> Option<(u64, u64, u64)> {
    let text = parts?;
    let mut numbers = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        if character.is_ascii_digit() {
            current.push(character);
            index += 1;
        } else if character == '.' && !current.is_empty() && numbers.len() < 2 {
            numbers.push(current.parse::<u64>().ok()?);
            current.clear();
            index += 1;
        } else {
            break;
        }
    }
    if current.is_empty() {
        return None;
    }
    numbers.push(current.parse::<u64>().ok()?);
    Some((
        *numbers.first().unwrap_or(&0),
        *numbers.get(1).unwrap_or(&0),
        *numbers.get(2).unwrap_or(&0),
    ))
}

/// `semver.coerce`: the first numeric release found in the text, missing parts zero-filled.
pub fn coerce_version(text: &str) -> Option<(u64, u64, u64)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_digit() {
            let start = index;
            while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'.') {
                index += 1;
            }
            let candidate = &text[start..index];
            // Node-semver drops leading zeros from each numeric part.
            let normalized = candidate
                .split('.')
                .take(3)
                .map(|part| {
                    let trimmed = part.trim_start_matches('0');
                    if trimmed.is_empty() { "0" } else { trimmed }
                })
                .collect::<Vec<_>>()
                .join(".");
            if let Some(version) = parse_version(Some(&normalized)) {
                return Some(version);
            }
        }
        index += 1;
    }
    None
}

fn compare_versions(left: (u64, u64, u64), right: (u64, u64, u64)) -> Ordering {
    left.0
        .cmp(&right.0)
        .then(left.1.cmp(&right.1))
        .then(left.2.cmp(&right.2))
}

pub fn is_below_requirement(pinned: &str, minimum: &str) -> CoreResult<bool> {
    let (Some(have), Some(need)) = (coerce_version(pinned), coerce_version(minimum)) else {
        return Ok(false);
    };
    Ok(compare_versions(have, need) == Ordering::Less)
}

/// The Node.js and Python versions a repository pins, as written in its files.
pub fn read_pinned_runtimes(root: &str) -> CoreResult<Value> {
    let tool_versions_text = read_optional(&join(root, ".tool-versions"))?.unwrap_or_default();
    let tools =
        parse_tool_version_entries(&tool_versions_text, Some(&json!({"spacedComments": true})))?;
    let tool_version = |name: &str| -> Option<String> {
        tools.iter().find_map(|entry| {
            let tool = entry.get("tool")?.as_str()?;
            let tail = entry.get("tail")?.as_str()?;
            if tool.to_lowercase() == name && !tail.is_empty() {
                tail.split_whitespace().next().map(str::to_owned)
            } else {
                None
            }
        })
    };
    let mut mise_pins = Vec::new();
    for file in MISE_FILES {
        if let Some(contents) = read_optional(&join(root, file))? {
            mise_pins.extend(parse_mise_pins(&contents)?);
        }
    }
    let valid_mise_value = |value: &str| -> bool {
        let Some(rest) = value.strip_prefix('v') else {
            return regex_simple_version(value);
        };
        regex_simple_version(rest)
    };
    let mise_version = |purl: &str| -> Option<String> {
        mise_pins.iter().find_map(|pin| {
            let pin_purl = pin.get("purl")?.as_str()?;
            let value = pin.get("value")?.as_str()?;
            (pin_purl == purl && valid_mise_value(value)).then(|| value.to_owned())
        })
    };
    let nvmrc = read_optional(&join(root, ".nvmrc"))?;
    let node_version = read_optional(&join(root, ".node-version"))?;
    let node = nvmrc
        .as_deref()
        .map(js_trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            node_version
                .as_deref()
                .map(js_trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        })
        .or_else(|| tool_version("nodejs"))
        .or_else(|| tool_version("node"))
        .or_else(|| mise_version("pkg:generic/nodejs"));
    let python = read_optional(&join(root, ".python-version"))?
        .as_deref()
        .map(js_trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .or_else(|| tool_version("python"))
        .or_else(|| mise_version("pkg:generic/python"));
    let mut result = Map::new();
    if let Some(node) = node.filter(|value| coerce_version(value).is_some()) {
        result.insert("node".to_owned(), Value::String(node));
    }
    if let Some(python) = python.filter(|value| coerce_version(value).is_some()) {
        result.insert("python".to_owned(), Value::String(python));
    }
    Ok(Value::Object(result))
}

fn regex_simple_version(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    (1..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

const RUNTIME_NAMES: [(&str, &str); 2] = [("node", "Node.js"), ("python", "Python")];

/// One warning per runtime whose pinned version is below what the replacement needs.
pub fn runtime_conflicts(
    replacement: &str,
    requires: &ReplacementRequirements,
    pinned: &Value,
) -> CoreResult<Vec<String>> {
    let mut warnings = Vec::new();
    for (key, name) in RUNTIME_NAMES {
        let minimum = match key {
            "node" => requires.node.as_deref(),
            _ => requires.python.as_deref(),
        };
        let have = pinned.get(key).and_then(Value::as_str);
        if let (Some(minimum), Some(have)) = (minimum, have)
            && !minimum.is_empty()
            && is_below_requirement(have, minimum)?
        {
            warnings.push(format!(
                    "Warning: {replacement} requires {name} {minimum} or newer, but this repository pins {name} {have}. Upgrade the runtime first or choose another replacement."
                ));
        }
    }
    Ok(warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_pinned_versions_like_node_semver() {
        assert!(is_below_requirement("16", "18.0.0").unwrap());
        assert!(!is_below_requirement("18.2.0", "18.0.0").unwrap());
        assert!(is_below_requirement("3.8", "3.9").unwrap());
        assert!(!is_below_requirement("lts/*", "18.0.0").unwrap());
        assert_eq!(coerce_version("v16.20.0"), Some((16, 20, 0)));
        assert_eq!(coerce_version(">=3.8, <3.11"), Some((3, 8, 0)));
    }

    #[test]
    fn reads_pinned_files() {
        let root = std::env::temp_dir().join(format!("offing-runtime-pin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(".nvmrc"), "v16.20.0\n").unwrap();
        std::fs::write(
            root.join(".tool-versions"),
            "python 3.9.18\nnodejs 20.1.0\n",
        )
        .unwrap();
        let result = read_pinned_runtimes(root.to_str().unwrap()).unwrap();
        assert_eq!(result, json!({"node": "v16.20.0", "python": "3.9.18"}));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
