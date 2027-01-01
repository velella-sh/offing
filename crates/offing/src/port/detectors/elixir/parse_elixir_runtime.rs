//! Port of `src/detectors/elixir/parse-elixir-runtime.ts`.

use crate::port::required::CoreResult;
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static PINNED_ELIXIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[1-9][0-9]*\.[0-9]+(?:\.[0-9]+)?(?:-otp-[1-9][0-9]*)?$").expect("elixir version")
});
static PINNED_ERLANG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[1-9][0-9]*(?:\.[0-9]+)?(?:\.[0-9]+)?$").expect("erlang version")
});
static OTP_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"-otp-([1-9][0-9]*)$").expect("otp suffix"));

pub fn elixir_version(value: &str) -> String {
    match value.rfind("-otp-") {
        Some(index) => value[..index].to_owned(),
        None => value.to_owned(),
    }
}

pub fn otp_from_elixir_pin(value: &str) -> Option<String> {
    OTP_SUFFIX
        .captures(value)
        .and_then(|found| found.get(1))
        .map(|found| found.as_str().to_owned())
}

pub fn elixir_declarations(value: &str, line: f64) -> Vec<Value> {
    if !PINNED_ELIXIR.is_match(value) {
        return Vec::new();
    }
    let mut declarations =
        vec![json!({"kind": "elixir", "value": elixir_version(value), "line": line})];
    if let Some(otp) = otp_from_elixir_pin(value) {
        declarations.push(json!({"kind": "erlang", "value": otp, "line": line}));
    }
    declarations
}

pub fn erlang_declarations(value: &str, line: f64) -> Vec<Value> {
    if PINNED_ERLANG.is_match(value) {
        vec![json!({"kind": "erlang", "value": value, "line": line})]
    } else {
        Vec::new()
    }
}

pub fn parse_tool_versions(contents: &str) -> CoreResult<Vec<Value>> {
    let options = json!({"maxBytes": MAXIMUM_INPUT_BYTES, "maxLine": MAXIMUM_LINE_LENGTH});
    let mut declarations = Vec::new();
    for entry in parse_tool_version_entries(contents, Some(&options))? {
        let tool = entry.get("tool").and_then(Value::as_str).unwrap_or("");
        let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let versions: Vec<&str> = entry
            .get("versions")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if tool == "elixir" {
            if versions
                .iter()
                .any(|version| !PINNED_ELIXIR.is_match(version))
            {
                continue;
            }
            for value in versions {
                declarations.extend(elixir_declarations(value, line));
            }
        } else if tool == "erlang" {
            if versions
                .iter()
                .any(|version| !PINNED_ERLANG.is_match(version))
            {
                continue;
            }
            for value in versions {
                declarations.push(json!({"kind": "erlang", "value": value, "line": line}));
            }
        }
    }
    Ok(declarations)
}
