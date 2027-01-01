//! Port of `src/detectors/game-engines/parse-godot.ts`.

use crate::port::detectors::special_support::{js_space_pattern, js_trim, split_crlf_lines};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
static FEATURES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r"^config/features\s*=\s*PackedStringArray\((.*)\)\s*$",
    ))
    .expect("godot features")
});
static ENGINE_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""([0-9]{1,3}\.[0-9]{1,3})""#).expect("godot version"));

pub fn parse_godot_project(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut section = String::new();
    for (index, line) in split_crlf_lines(contents).into_iter().enumerate() {
        if line.starts_with('[') {
            section = js_trim(&line).to_owned();
        }
        if section != "[application]" {
            continue;
        }
        let value = FEATURES
            .captures(&line)
            .and_then(|found| found.get(1))
            .and_then(|features| ENGINE_VERSION.captures(features.as_str()))
            .and_then(|found| found.get(1))
            .map(|found| found.as_str().to_owned());
        if let Some(value) = value {
            return Ok(vec![json!({"value": value, "line": (index + 1) as f64})]);
        }
    }
    Ok(Vec::new())
}
