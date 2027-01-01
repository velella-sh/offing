//! Port of `src/detectors/rust/parse-rust-toolchain.ts`.

use crate::port::detectors::rust::toml_lines::{
    MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH, read_toml_lines, string_value, strip_comment,
};
use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static LEGACY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._-]+$").expect("legacy channel"));

fn split_crlf_lines(contents: &str) -> Vec<&str> {
    contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

pub fn parse_rust_toolchain(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut meaningful: Vec<(String, f64, bool)> = Vec::new();
    for (index, raw) in split_crlf_lines(contents).into_iter().enumerate() {
        let stripped = strip_comment(raw)?;
        meaningful.push((
            js_trim(&stripped).to_owned(),
            (index + 1) as f64,
            raw.encode_utf16().count() > MAXIMUM_LINE_LENGTH,
        ));
    }
    if meaningful.iter().any(|entry| entry.2) {
        return Ok(Vec::new());
    }
    let content: Vec<&(String, f64, bool)> = meaningful
        .iter()
        .filter(|entry| !entry.0.is_empty())
        .collect();
    if content.len() == 1 {
        let only = content[0];
        if LEGACY.is_match(&only.0) {
            return Ok(vec![json!({"value": only.0, "line": only.1})]);
        }
    }
    let Some(lines) = read_toml_lines(contents)? else {
        return Ok(Vec::new());
    };
    let mut declarations = Vec::new();
    for entry in lines {
        if entry.get("table").and_then(Value::as_str) != Some("toolchain")
            || entry.get("key").and_then(Value::as_str) != Some("channel")
        {
            continue;
        }
        let Some(value) = string_value(entry.get("value").and_then(Value::as_str))? else {
            continue;
        };
        if !value.is_empty() {
            declarations.push(json!({
                "value": value,
                "line": entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
            }));
        }
    }
    Ok(declarations)
}
