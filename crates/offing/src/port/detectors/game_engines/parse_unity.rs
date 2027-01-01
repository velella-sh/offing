//! Port of `src/detectors/game-engines/parse-unity.ts`.

use crate::port::detectors::special_support::{js_space_pattern, split_crlf_lines};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
static EDITOR_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r"^m_EditorVersion:\s*([0-9]{1,5}\.[0-9]{1,3}\.[0-9]{1,4})(?:[abfp][0-9]+(?:c[0-9]+)?)?\s*$",
    ))
    .expect("unity version")
});

pub fn parse_unity_version(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    for (index, line) in split_crlf_lines(contents).into_iter().enumerate() {
        if let Some(value) = EDITOR_VERSION
            .captures(&line)
            .and_then(|found| found.get(1))
            .map(|found| found.as_str().to_owned())
        {
            return Ok(vec![json!({"value": value, "line": (index + 1) as f64})]);
        }
    }
    Ok(Vec::new())
}
