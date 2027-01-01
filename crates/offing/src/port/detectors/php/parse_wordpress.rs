//! Port of `src/detectors/php/parse-wordpress.ts`.

use crate::port::required::CoreResult;
use fancy_regex::Regex;
use regex::Regex as PlainRegex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
const HEADER_BYTES: usize = 8 * 1024;
static HEADER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[\s*#/@]*(Requires PHP|Tested up to)\s*:\s*([0-9]+\.[0-9]+(?:\.[0-9]+)?)\s*$")
        .expect("header")
});
static CORE_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^\s*\$wp_version\s*=\s*(["'])([0-9]+\.[0-9]+(?:\.[0-9]+)?)(?:-[A-Za-z0-9_.-]+)?\1\s*;"#,
    )
    .expect("core version")
});
static README_HEAD: LazyLock<PlainRegex> =
    LazyLock::new(|| PlainRegex::new(r"^\u{FEFF}?\s*===.+===").expect("readme head"));
static PLUGIN_NAME: LazyLock<PlainRegex> =
    LazyLock::new(|| PlainRegex::new(r"(?im)^[\s*#/@]*Plugin Name\s*:").expect("plugin name"));

fn slice_utf16(contents: &str, max_units: usize) -> String {
    let units: Vec<u16> = contents.encode_utf16().take(max_units).collect();
    String::from_utf16_lossy(&units)
}

fn split_crlf_lines(contents: &str) -> Vec<&str> {
    contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

fn headers(contents: &str) -> Vec<Value> {
    let mut found = Vec::new();
    let prefix = slice_utf16(contents, HEADER_BYTES);
    for (index, line) in split_crlf_lines(&prefix).into_iter().enumerate() {
        if let Ok(Some(found_match)) = HEADER.captures(line)
            && let (Some(kind), Some(value)) = (found_match.get(1), found_match.get(2))
        {
            let kind_text = if kind.as_str().to_lowercase() == "requires php" {
                "requires-php"
            } else {
                "tested-up-to"
            };
            found.push(json!({
                "kind": kind_text,
                "value": value.as_str(),
                "line": (index + 1) as f64,
            }));
        }
    }
    found
}

pub fn parse_wordpress_readme(contents: &str) -> CoreResult<Vec<Value>> {
    let prefix = slice_utf16(contents, HEADER_BYTES);
    Ok(if README_HEAD.is_match(&prefix) {
        headers(contents)
    } else {
        Vec::new()
    })
}

pub fn parse_wordpress_plugin(contents: &str) -> CoreResult<Vec<Value>> {
    let prefix = slice_utf16(contents, HEADER_BYTES);
    Ok(if PLUGIN_NAME.is_match(&prefix) {
        headers(contents)
    } else {
        Vec::new()
    })
}

pub fn parse_wordpress_version(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    for (index, line) in split_crlf_lines(contents).into_iter().enumerate() {
        if let Ok(Some(found)) = CORE_VERSION.captures(line)
            && let Some(value) = found.get(2)
        {
            return Ok(vec![json!({
                "kind": "core",
                "value": value.as_str(),
                "line": (index + 1) as f64,
            })]);
        }
    }
    Ok(Vec::new())
}
