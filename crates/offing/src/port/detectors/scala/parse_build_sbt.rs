//! Port of `src/detectors/scala/parse-build-sbt.ts`.

use super::parse_scala_version::{
    MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH, js_trim, split_crlf_lf,
};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static SCALA_VERSION_SETTING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*(?:(?:ThisBuild[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*/[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*)?scalaVersion|scalaVersion[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+in[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+ThisBuild)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*:=[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*"([^"${]*)"[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*,?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*$"#,
    )
    .expect("scala version setting")
});
static LINE_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"//[^\n\r\x{2028}\x{2029}]*$").expect("line comment"));
static BLOCK_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/\*[^\n\r\x{2028}\x{2029}]*?\*/").expect("block comment"));

pub fn parse_build_sbt(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let without_line = LINE_COMMENT.replace(raw_line, "");
        let without_comment = BLOCK_COMMENT.replace_all(&without_line, "");
        let Some(captures) = SCALA_VERSION_SETTING.captures(&without_comment) else {
            continue;
        };
        let value = js_trim(captures.get(1).map(|m| m.as_str()).unwrap_or(""));
        if value.is_empty() {
            continue;
        }
        declarations.push(json!({
            "kind": "scala",
            "value": value,
            "line": (index + 1) as u64,
        }));
    }
    declarations
}
