//! Port of `src/detectors/elixir/parse-mix-exs.ts`.

use super::parse_elixir_runtime::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};
use crate::port::detectors::special_support::{js_space_pattern, js_trim, split_crlf_lines};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static ELIXIR_CONSTRAINT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r##"^\s*elixir:\s*"([^"#{]*)"\s*,?\s*$"##))
        .expect("elixir constraint")
});
static HEX_DEP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r##"^\s*\{:([a-z][a-z0-9_]*),\s*"([^"#{]*)"(?:\s*,|\s*\})"##,
    ))
    .expect("hex dep")
});
static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"\s#.*$")).expect("comment"));

pub fn parse_mix_exs(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let without_comment = COMMENT.replace(&raw_line, "");
        let line = (index + 1) as f64;
        if let Some(captures) = ELIXIR_CONSTRAINT.captures(&without_comment) {
            let value = js_trim(captures.get(1).map_or("", |m| m.as_str())).to_owned();
            if !value.is_empty() {
                declarations.push(json!({"kind": "elixir", "value": value, "line": line}));
            }
            continue;
        }
        if let Some(captures) = HEX_DEP.captures(&without_comment) {
            let name = captures.get(1).map_or("", |m| m.as_str());
            let value = js_trim(captures.get(2).map_or("", |m| m.as_str())).to_owned();
            if !value.is_empty() {
                declarations
                    .push(json!({"kind": "package", "name": name, "value": value, "line": line}));
            }
        }
    }
    Ok(declarations)
}
