//! Port of `src/detectors/rust/parse-cargo-lock.ts`.

use crate::port::detectors::rust::toml_lines::{read_toml_lines, string_value};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static REGISTRY_SOURCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:registry|sparse)\+").expect("registry source"));

#[derive(Default)]
struct Current {
    name: Option<String>,
    version: Option<String>,
    version_line: Option<f64>,
    source: Option<String>,
}

fn finish(current: &mut Option<Current>, packages: &mut Vec<Value>) {
    if let Some(entry) = current.take()
        && let (Some(name), Some(version), Some(line), Some(source)) =
            (entry.name, entry.version, entry.version_line, entry.source)
        && !name.is_empty()
        && REGISTRY_SOURCE.is_match(&source)
    {
        packages.push(json!({"crate": name, "value": version, "line": line}));
    }
    *current = None;
}

pub fn parse_cargo_lock(contents: &str) -> CoreResult<Vec<Value>> {
    let Some(lines) = read_toml_lines(contents)? else {
        return Ok(Vec::new());
    };
    let mut packages = Vec::new();
    let mut current: Option<Current> = None;
    for entry in lines {
        if let Some(header) = entry.get("header").and_then(Value::as_str) {
            finish(&mut current, &mut packages);
            let array_table = entry
                .get("arrayTable")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if array_table && header == "package" {
                current = Some(Current::default());
            }
            continue;
        }
        let Some(entry_current) = current.as_mut() else {
            continue;
        };
        let Some(key) = entry.get("key").and_then(Value::as_str) else {
            continue;
        };
        let Some(value) = string_value(entry.get("value").and_then(Value::as_str))? else {
            continue;
        };
        match key {
            "name" => entry_current.name = Some(value),
            "version" => {
                entry_current.version = Some(value);
                entry_current.version_line = entry.get("line").and_then(Value::as_f64);
            }
            "source" => entry_current.source = Some(value),
            _ => {}
        }
    }
    finish(&mut current, &mut packages);
    Ok(packages)
}
