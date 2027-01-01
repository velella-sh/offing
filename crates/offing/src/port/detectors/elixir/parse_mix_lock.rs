//! Port of `src/detectors/elixir/parse-mix-lock.ts`.

use super::parse_elixir_runtime::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};
use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static HEX_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r##"^\s*"([a-z][a-z0-9_]*)":\s*\{:hex,\s*:([a-z][a-z0-9_]*),\s*"([^"#{}]*)""##)
        .expect("hex entry")
});

pub fn parse_mix_lock(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in contents.split('\n').enumerate() {
        let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let Some(captures) = HEX_ENTRY.captures(raw_line) else {
            continue;
        };
        let name = captures.get(1).map_or("", |m| m.as_str());
        let atom = captures.get(2).map_or("", |m| m.as_str());
        let value = js_trim(captures.get(3).map_or("", |m| m.as_str())).to_owned();
        if name != atom || value.is_empty() {
            continue;
        }
        declarations.push(json!({"kind": "locked-package", "name": name, "value": value, "line": (index + 1) as f64}));
    }
    Ok(declarations)
}
