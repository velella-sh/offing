//! Port of `src/autopilot/limits/secrets.ts`.

use crate::port::autopilot::limits::config::AUTOPILOT_DRIVERS;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::sync::OnceLock;

const INHERITED: [&str; 6] = ["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "SYSTEMROOT"];
const CREDENTIALS: [(&str, &str); 4] = [
    ("claude", "ANTHROPIC_API_KEY"),
    ("codex", "OPENAI_API_KEY"),
    ("gemini", "GEMINI_API_KEY"),
    ("aider", "OPENAI_API_KEY"),
];

fn secret_patterns() -> &'static [fancy_regex::Regex; 4] {
    static PATTERNS: OnceLock<[fancy_regex::Regex; 4]> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            fancy_regex::Regex::new(
                r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|$)",
            )
            .unwrap(),
            fancy_regex::Regex::new(r"(?<![A-Za-z0-9_])(?:AKIA|ASIA)[A-Z0-9]{16}(?![A-Za-z0-9_])").unwrap(),
            fancy_regex::Regex::new(
                r"(?<![A-Za-z0-9_])(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})(?![A-Za-z0-9_])",
            )
            .unwrap(),
            fancy_regex::Regex::new(
                r"(?<![A-Za-z0-9_])(?:sk-(?:ant-|proj-)?[A-Za-z0-9_-]{20,}|AIza[A-Za-z0-9_-]{35}|xox[baprs]-[A-Za-z0-9-]{12,})(?![A-Za-z0-9_-])",
            )
            .unwrap(),
        ]
    })
}

fn byte_ranges(text: &str, values: &[String]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    for pattern in secret_patterns() {
        for found in pattern.find_iter(text).flatten() {
            ranges.push((found.start(), found.end()));
        }
    }
    for value in values {
        if value.is_empty() {
            continue;
        }
        let mut start = text.find(value.as_str());
        while let Some(index) = start {
            let end = index + value.len();
            ranges.push((index, end));
            let next = index + value.chars().next().map(char::len_utf8).unwrap_or(1);
            if next > text.len() {
                break;
            }
            start = text[next..]
                .find(value.as_str())
                .map(|offset| next + offset);
        }
    }
    ranges.sort_by_key(|(start, _)| *start);
    ranges
}

fn utf16_offset(text: &str, byte_offset: usize) -> f64 {
    text[..byte_offset].encode_utf16().count() as f64
}

/// Byte ranges, converted to the UTF-16 code-unit indices the JavaScript API returns.
pub fn secret_ranges(text: &str, values: &[String]) -> Vec<(f64, f64)> {
    byte_ranges(text, values)
        .into_iter()
        .map(|(start, end)| (utf16_offset(text, start), utf16_offset(text, end)))
        .collect()
}

pub fn redact(text: &str, values: &[String]) -> String {
    let mut result = String::new();
    let mut claimed = 0usize;
    for (start, end) in byte_ranges(text, values) {
        if start >= claimed {
            result.push_str(&text[claimed..start]);
            result.push_str("[REDACTED]");
        }
        claimed = claimed.max(end);
    }
    if claimed <= text.len() {
        result.push_str(&text[claimed..]);
    }
    result
}

#[derive(Clone, Debug)]
pub struct ChildEnvironments {
    pub agent: Map<String, Value>,
    pub tests: Map<String, Value>,
    pub secrets: Vec<String>,
}

impl ChildEnvironments {
    pub fn contains_secret(&self, text: &str) -> bool {
        secret_patterns()
            .iter()
            .any(|pattern| pattern.is_match(text).unwrap_or(false))
            || self.secrets.iter().any(|value| text.contains(value))
    }

    pub fn redact(&self, text: &str) -> String {
        redact(text, &self.secrets)
    }
}

fn credential_for(driver: &str) -> Option<&'static str> {
    CREDENTIALS
        .iter()
        .find(|(name, _)| *name == driver)
        .map(|(_, credential)| *credential)
}

/// Construct complete child environments, never deltas to merge into the current process environment.
pub fn child_environments(
    source: &Value,
    driver: &str,
    secret_env: &[String],
) -> ChildEnvironments {
    let marked: BTreeSet<String> = secret_env.iter().map(|name| name.to_uppercase()).collect();
    let mut secret_names = marked.clone();
    for (_, credential) in &CREDENTIALS {
        secret_names.insert((*credential).to_string());
    }
    let credential = credential_for(driver);
    let mut tests = Map::new();
    let mut secrets = Vec::new();
    let mut seen_secrets = BTreeSet::new();
    if let Some(source) = source.as_object() {
        for (name, value) in source {
            let Some(value) = value.as_str() else {
                continue;
            };
            let normalized = name.to_uppercase();
            if secret_names.contains(&normalized)
                && !value.is_empty()
                && seen_secrets.insert(value.to_string())
            {
                secrets.push(value.to_string());
            }
            if INHERITED.contains(&normalized.as_str()) && !marked.contains(&normalized) {
                tests.insert(name.clone(), Value::String(value.to_string()));
            }
        }
    }
    let key = credential.and_then(|credential| {
        source
            .as_object()
            .and_then(|object| object.get(credential))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
    });
    let mut agent = tests.clone();
    if let (Some(credential), Some(key)) = (credential, key) {
        agent.insert(credential.to_string(), Value::String(key.to_string()));
    }
    ChildEnvironments {
        agent,
        tests,
        secrets,
    }
}

pub fn driver_names() -> &'static [&'static str; 6] {
    &AUTOPILOT_DRIVERS
}
