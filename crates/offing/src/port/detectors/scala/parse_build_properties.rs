//! Port of `src/detectors/scala/parse-build-properties.ts`.

use super::parse_scala_version::{
    MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH, js_trim, split_crlf_lf, strip_hash_comment,
};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub static PINNED_SBT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$").expect("pinned sbt version")
});

static SBT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*sbt\.version[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*=[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*([^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*$",
    )
    .expect("sbt version")
});

pub fn parse_build_properties(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let text = js_trim(strip_hash_comment(raw_line));
        if text.is_empty() {
            continue;
        }
        let Some(captures) = SBT_VERSION.captures(text) else {
            continue;
        };
        let value = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        if !PINNED_SBT_VERSION.is_match(value) {
            continue;
        }
        declarations.push(json!({
            "kind": "sbt",
            "value": value,
            "line": (index + 1) as u64,
        }));
    }
    declarations
}
