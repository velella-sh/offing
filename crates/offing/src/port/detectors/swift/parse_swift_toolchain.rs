//! Port of `src/detectors/swift/parse-swift-toolchain.ts`.

use crate::port::detectors::special_support::{js_trim, split_crlf_lines};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static PINNED_TOOLCHAIN_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+\.[0-9]+(?:\.[0-9]+)*$").expect("toolchain version"));

fn parse_single_pin(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lines(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let value = js_trim(&raw_line);
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        if !PINNED_TOOLCHAIN_VERSION.is_match(value) {
            return Ok(Vec::new());
        }
        declarations.push(json!({"value": value, "line": (index + 1) as f64}));
    }
    if declarations.len() == 1 {
        Ok(declarations)
    } else {
        Ok(Vec::new())
    }
}

pub fn parse_swift_version(contents: &str) -> CoreResult<Vec<Value>> {
    parse_single_pin(contents)
}

pub fn parse_xcode_version(contents: &str) -> CoreResult<Vec<Value>> {
    parse_single_pin(contents)
}
