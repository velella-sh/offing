//! Port of `src/detectors/deno/parse.ts`.

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::detectors::package_support::number_value;
use crate::port::detectors::rust::toml_lines::{read_toml_lines, string_value};
use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static RANGE_MARKERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[~^><=*$]").expect("range marker"));
static LATEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[^A-Za-z0-9_])latest(?:$|[^A-Za-z0-9_])").expect("latest")
});
static PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:bun-v?|deno-v?|v)").expect("prefix"));
static EXACT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$").expect("exact")
});

pub fn exact_version_pin(text: &str) -> CoreResult<Option<String>> {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return Ok(None);
    }
    if RANGE_MARKERS.is_match(trimmed) || LATEST.is_match(trimmed) {
        return Ok(None);
    }
    let cleaned = PREFIX.replace(trimmed, "");
    Ok(EXACT.is_match(&cleaned).then(|| cleaned.into_owned()))
}

pub fn strip_line_comment(line: &str) -> String {
    match line.find('#') {
        Some(index) => line[..index].to_owned(),
        None => line.to_owned(),
    }
}

fn declaration(kind: &str, value: String, line: f64) -> Value {
    json!({"kind": kind, "value": value, "line": number_value(line)})
}

fn split_crlf_lines(contents: &str) -> Vec<&str> {
    contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

pub fn parse_bun_version(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    for (index, raw) in split_crlf_lines(contents).into_iter().enumerate() {
        if raw.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let stripped = strip_line_comment(raw);
        let text = js_trim(&stripped).to_owned();
        if text.is_empty() {
            continue;
        }
        if let Some(value) = exact_version_pin(&text)? {
            return Ok(vec![declaration("bun-runtime", value, (index + 1) as f64)]);
        }
        break;
    }
    Ok(Vec::new())
}

pub fn parse_bunfig(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let Some(lines) = read_toml_lines(contents)? else {
        return Ok(Vec::new());
    };
    let mut declarations = Vec::new();
    for entry in lines {
        let table = entry.get("table").and_then(Value::as_str).unwrap_or("");
        if !matches!(table, "" | "runtime" | "bun" | "install") {
            continue;
        }
        let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
        if !matches!(key, "version" | "bun" | "bunVersion" | "runtime") {
            continue;
        }
        let Some(value) = string_value(entry.get("value").and_then(Value::as_str))? else {
            continue;
        };
        if let Some(exact) = exact_version_pin(&value)? {
            let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            declarations.push(declaration("bun-runtime", exact, line));
        }
    }
    Ok(declarations)
}

fn check_member(
    parent: Option<&Value>,
    key: &str,
    kind: &str,
    out: &mut Vec<Value>,
) -> CoreResult<()> {
    let Some(entry) = member(parent, key)? else {
        return Ok(());
    };
    let value = entry.get("value");
    if value
        .and_then(|value| value.get("kind"))
        .and_then(Value::as_str)
        != Some("string")
    {
        return Ok(());
    }
    let Some(text) = value
        .and_then(|value| value.get("value"))
        .and_then(Value::as_str)
    else {
        return Ok(());
    };
    if let Some(exact) = exact_version_pin(text)? {
        let line = value
            .and_then(|value| value.get("line"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        out.push(declaration(kind, exact, line));
    }
    Ok(())
}

pub fn parse_deno_json(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let root = read_json_lines(contents, &json!({"comments": true}))?;
    let Some(root) = root.as_ref() else {
        return Ok(Vec::new());
    };
    if root.get("kind").and_then(Value::as_str) != Some("object") {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    check_member(Some(root), "deno", "deno-runtime", &mut declarations)?;
    check_member(Some(root), "bun", "bun-runtime", &mut declarations)?;
    if let Some(runtime) = member(Some(root), "runtime")?
        && let Some(value) = runtime.get("value")
    {
        match value.get("kind").and_then(Value::as_str) {
            Some("string") => {
                if let Some(text) = value.get("value").and_then(Value::as_str)
                    && let Some(exact) = exact_version_pin(text)?
                {
                    let line = value.get("line").and_then(Value::as_f64).unwrap_or(0.0);
                    declarations.push(declaration("deno-runtime", exact, line));
                }
            }
            Some("object") => {
                check_member(Some(value), "deno", "deno-runtime", &mut declarations)?;
                check_member(Some(value), "bun", "bun-runtime", &mut declarations)?;
            }
            _ => {}
        }
    }
    if let Some(engines) = member(Some(root), "engines")?
        && let Some(value) = engines.get("value")
        && value.get("kind").and_then(Value::as_str) == Some("object")
    {
        check_member(Some(value), "deno", "deno-runtime", &mut declarations)?;
        check_member(Some(value), "bun", "bun-runtime", &mut declarations)?;
    }
    Ok(declarations)
}

pub fn parse_deno_json_check_member(
    parent: &Value,
    key: &str,
    kind: &str,
) -> CoreResult<Vec<Value>> {
    let mut out = Vec::new();
    check_member(Some(parent), key, kind, &mut out)?;
    Ok(out)
}
