//! Port of `src/detectors/ruby/parse-gemfile-lock.ts`.

use super::parse_ruby_runtime::{PINNED_RUBY_VERSION, is_js_whitespace, js_trim};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub use super::parse_ruby_runtime::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};

static RESOLVED_GEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {4}([A-Za-z0-9_.-]+) \(([^()]*)\)$").expect("resolved gem"));
static BROKEN_SPEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^ {4}[^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+ \(",
    )
    .expect("broken spec")
});
static RUBY_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*ruby[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+([^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*$",
    )
    .expect("ruby line")
});

fn split_crlf_lf(contents: &str) -> Vec<&str> {
    let bytes = contents.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(&contents[start..end]);
            start = index + 1;
        }
    }
    lines.push(&contents[start..]);
    lines
}

fn trim_end_js(text: &str) -> &str {
    text.trim_end_matches(is_js_whitespace)
}

struct LockState {
    declarations: Vec<Value>,
    section: String,
    specs: bool,
    malformed: bool,
}

fn read_spec(state: &mut LockState, raw_line: &str, line: u64) {
    let trimmed = trim_end_js(raw_line);
    let Some(captures) = RESOLVED_GEM.captures(trimmed) else {
        if BROKEN_SPEC.is_match(raw_line) {
            state.malformed = true;
        }
        return;
    };
    let name = captures.get(1).map(|m| m.as_str()).unwrap_or("");
    let value = captures.get(2).map(|m| m.as_str()).unwrap_or("");
    if value.is_empty() {
        state.malformed = true;
    } else {
        state.declarations.push(json!({
            "kind": "gem",
            "name": name,
            "value": value,
            "line": line,
        }));
    }
}

fn read_ruby_version(state: &mut LockState, raw_line: &str, line: u64) {
    let Some(captures) = RUBY_LINE.captures(raw_line) else {
        return;
    };
    let pinned = captures.get(1).map(|m| m.as_str()).unwrap_or("");
    if PINNED_RUBY_VERSION.is_match(pinned) {
        state.declarations.push(json!({
            "kind": "ruby",
            "value": pinned,
            "line": line,
        }));
    }
}

pub fn parse_gemfile_lock(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let mut state = LockState {
        declarations: Vec::new(),
        section: String::new(),
        specs: false,
        malformed: false,
    };
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let line = (index + 1) as u64;
        let starts_whitespace = raw_line.chars().next().is_some_and(is_js_whitespace);
        if !raw_line.is_empty() && !starts_whitespace {
            state.section = js_trim(raw_line).to_owned();
            state.specs = false;
        } else if state.section == "GEM" && js_trim(raw_line) == "specs:" {
            state.specs = true;
        } else if state.section == "GEM" && state.specs {
            read_spec(&mut state, raw_line, line);
        } else if state.section == "RUBY VERSION" {
            read_ruby_version(&mut state, raw_line, line);
        }
    }
    if state.malformed {
        Vec::new()
    } else {
        state.declarations
    }
}
