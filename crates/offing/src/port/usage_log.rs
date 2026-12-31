//! Port of `src/usage-log.ts`.

use std::io::Write;
use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use indexmap::{IndexMap, IndexSet};
use serde_json::{Map, Value};
use velella_ebb::validate::js::{number, parse as js_parse, stringify};

use crate::port::cache_paths::default_cache_directory;
use crate::port::required::{CoreResult, JsError, js_trim};

pub const USAGE_SCHEMA_VERSION: &str = "offing.usage.v1";

const STATUSES: [&str; 4] = ["affected", "version-dependent", "not-affected", "no-data"];

fn process_env() -> Value {
    let mut map = Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

fn env_string(env: Option<&Value>, key: &str) -> Option<String> {
    if let Some(env) = env {
        return env.get(key).and_then(Value::as_str).map(str::to_owned);
    }
    std::env::var(key).ok()
}

fn env_ref(env: Option<&Value>) -> Option<Value> {
    match env {
        Some(value) => Some(value.clone()),
        None => Some(process_env()),
    }
}

fn join_path(base: &str, name: &str) -> String {
    Path::new(base).join(name).to_string_lossy().into_owned()
}

/// ```typescript
/// usageLogPath(env: NodeJS.ProcessEnv = process.env): string | undefined
/// ```
pub fn usage_log_path(env: Option<&Value>) -> CoreResult<Option<String>> {
    let raw = env_string(env, "OFFING_USAGE_LOG").unwrap_or_default();
    let value = js_trim(&raw).to_lowercase();
    if matches!(value.as_str(), "" | "0" | "false" | "off" | "no") {
        return Ok(None);
    }
    if matches!(value.as_str(), "1" | "true" | "on" | "yes") {
        let env_value = env_ref(env);
        let directory = default_cache_directory(env_value.as_ref(), None, None)?;
        return Ok(Some(join_path(&directory, "usage.jsonl")));
    }
    Ok(Some(js_trim(&raw).to_owned()))
}

fn iso_string(now: Option<&Value>) -> CoreResult<String> {
    match now {
        None => Ok(Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)),
        Some(Value::Number(number)) => {
            let millis = number.as_f64().unwrap_or(0.0) as i64;
            Ok(DateTime::from_timestamp_millis(millis)
                .unwrap_or_else(Utc::now)
                .to_rfc3339_opts(SecondsFormat::Millis, true))
        }
        Some(Value::String(text)) => match DateTime::parse_from_rfc3339(text) {
            Ok(parsed) => Ok(parsed
                .with_timezone(&Utc)
                .to_rfc3339_opts(SecondsFormat::Millis, true)),
            Err(_) => Ok(text.clone()),
        },
        Some(other) => Ok(other.to_string()),
    }
}

/// Appends one line for a finished check when logging is on. It never throws: a log problem must not fail a check.
pub fn record_check(check: &Value, env: Option<&Value>, now: Option<&Value>) -> CoreResult<()> {
    let Some(file) = usage_log_path(env)? else {
        return Ok(());
    };
    let mut entry = Map::new();
    entry.insert("at".into(), Value::String(iso_string(now)?));
    if let Some(purl) = check.get("purl") {
        entry.insert("purl".into(), purl.clone());
    }
    if let Some(version) = check.get("version") {
        entry.insert("version".into(), version.clone());
    }
    if let Some(status) = check.get("status") {
        entry.insert("status".into(), status.clone());
    }
    if let Some(severity) = check.get("severity") {
        entry.insert("severity".into(), severity.clone());
    }
    let rule_ids: Vec<Value> = check
        .get("findings")
        .and_then(Value::as_array)
        .map(|findings| {
            findings
                .iter()
                .map(|finding| finding.get("ruleId").cloned().unwrap_or(Value::Null))
                .collect()
        })
        .unwrap_or_default();
    entry.insert("ruleIds".into(), Value::Array(rule_ids));
    let line = format!("{}\n", stringify(&Value::Object(entry), 0));
    if let Some(parent) = Path::new(&file)
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut handle) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
    {
        let _ = handle.write_all(line.as_bytes());
    }
    Ok(())
}

/// ```typescript
/// parseEntry(line: string): UsageEntry | undefined
/// ```
pub fn parse_entry(line: &str) -> CoreResult<Option<Value>> {
    // shortcut: baseline JSON.parse preserves lone UTF-16 surrogates in purl/ruleIds; the
    // shared Rust JS parser maps them to U+FFFD because Rust strings are scalar values.
    let Ok(Value::Object(mut value)) = js_parse(line) else {
        return Ok(None);
    };
    if !matches!(value.get("at"), Some(Value::String(_))) {
        return Ok(None);
    }
    if !matches!(value.get("purl"), Some(Value::String(_))) {
        return Ok(None);
    }
    let Some(status) = value.get("status").and_then(Value::as_str) else {
        return Ok(None);
    };
    if !STATUSES.contains(&status) {
        return Ok(None);
    }
    let rule_ids: Vec<Value> = value
        .get("ruleIds")
        .and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(|id| id.as_str().map(|text| Value::String(text.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    value.insert("ruleIds".into(), Value::Array(rule_ids));
    Ok(Some(Value::Object(value)))
}

#[derive(Default)]
struct BlockedItem {
    count: f64,
    severity: Option<String>,
    rule_ids: IndexSet<String>,
}

/// Summarizes a log file. A missing file is an empty log.
pub fn summarize_usage(file: &str) -> CoreResult<Value> {
    let text = match std::fs::read(file) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    let mut checks = 0f64;
    let mut by_status: [f64; 4] = [0.0; 4];
    let mut blocked: IndexMap<String, BlockedItem> = IndexMap::new();
    let mut skipped = 0f64;
    let mut first_at: Option<String> = None;
    let mut last_at: Option<String> = None;
    for line in text.split('\n') {
        if js_trim(line).is_empty() {
            continue;
        }
        let Some(entry) = parse_entry(line)? else {
            skipped += 1.0;
            continue;
        };
        checks += 1.0;
        let status = entry
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("affected");
        if let Some(index) = STATUSES.iter().position(|candidate| *candidate == status) {
            by_status[index] += 1.0;
        }
        if let Some(at) = entry.get("at").and_then(Value::as_str) {
            if first_at
                .as_deref()
                .is_none_or(|current| at.encode_utf16().cmp(current.encode_utf16()).is_lt())
            {
                first_at = Some(at.to_owned());
            }
            if last_at
                .as_deref()
                .is_none_or(|current| at.encode_utf16().cmp(current.encode_utf16()).is_gt())
            {
                last_at = Some(at.to_owned());
            }
        }
        if status != "affected" {
            continue;
        }
        let purl = entry
            .get("purl")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let item = blocked.entry(purl).or_default();
        item.count += 1.0;
        if let Some(severity) = entry
            .get("severity")
            .and_then(Value::as_str)
            .filter(|severity| !severity.is_empty())
        {
            item.severity = Some(severity.to_owned());
        }
        if let Some(rule_ids) = entry.get("ruleIds").and_then(Value::as_array) {
            for id in rule_ids.iter().filter_map(Value::as_str) {
                item.rule_ids.insert(id.to_owned());
            }
        }
    }
    let mut blocked_rows: Vec<(String, BlockedItem)> = blocked.into_iter().collect();
    blocked_rows.sort_by(|left, right| {
        right
            .1
            .count
            .partial_cmp(&left.1.count)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| crate::port::collation::locale_compare(&left.0, &right.0))
    });
    let blocked_values: Vec<Value> = blocked_rows
        .into_iter()
        .map(|(purl, item)| {
            let mut rule_ids: Vec<String> = item.rule_ids.into_iter().collect();
            rule_ids.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
            let mut row = Map::new();
            row.insert("purl".into(), Value::String(purl));
            row.insert("count".into(), number(item.count));
            if let Some(severity) = item.severity {
                row.insert("severity".into(), Value::String(severity));
            }
            row.insert(
                "ruleIds".into(),
                Value::Array(rule_ids.into_iter().map(Value::String).collect()),
            );
            Value::Object(row)
        })
        .collect();
    let mut by_status_map = Map::new();
    for (index, status) in STATUSES.iter().enumerate() {
        by_status_map.insert((*status).into(), number(by_status[index]));
    }
    let mut summary = Map::new();
    summary.insert(
        "schemaVersion".into(),
        Value::String(USAGE_SCHEMA_VERSION.into()),
    );
    summary.insert("file".into(), Value::String(file.to_owned()));
    summary.insert("checks".into(), number(checks));
    summary.insert("byStatus".into(), Value::Object(by_status_map));
    summary.insert("blocked".into(), Value::Array(blocked_values));
    summary.insert("skipped".into(), number(skipped));
    if let Some(first_at) = first_at {
        summary.insert("firstAt".into(), Value::String(first_at));
    }
    if let Some(last_at) = last_at {
        summary.insert("lastAt".into(), Value::String(last_at));
    }
    Ok(Value::Object(summary))
}

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn lines_suffix(count: &Value) -> String {
    let number = count.as_f64().unwrap_or(0.0);
    format!(
        "{} unreadable line{}",
        crate::port::required::js_number(number),
        if number == 1.0 { "" } else { "s" }
    )
}

/// ```typescript
/// renderUsageText(summary: UsageSummary): string
/// ```
pub fn render_usage_text(summary: &Value) -> CoreResult<String> {
    let checks = summary.get("checks").and_then(Value::as_f64).unwrap_or(0.0);
    if checks == 0.0 {
        let skipped = summary.get("skipped").cloned().unwrap_or(number(0.0));
        let suffix = if skipped.as_f64().unwrap_or(0.0) > 0.0 {
            format!("\nSkipped {}.", lines_suffix(&skipped))
        } else {
            String::new()
        };
        return Ok(format!(
            "No checks recorded in {}.\nLogging is off unless OFFING_USAGE_LOG is set (1 for the default file, or a path). Nothing leaves this machine.{suffix}",
            string_field(summary, "file")
        ));
    }
    let by_status = summary.get("byStatus").unwrap_or(&Value::Null);
    let mut lines = vec![
        format!("Offing usage from {}", string_field(summary, "file")),
        format!(
            "Checks: {} ({} to {})",
            crate::port::required::js_number(checks),
            string_field(summary, "firstAt"),
            string_field(summary, "lastAt")
        ),
        format!(
            "  blocked (affected): {}",
            crate::port::required::js_number(
                by_status
                    .get("affected")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
            )
        ),
        format!(
            "  version-dependent:  {}",
            crate::port::required::js_number(
                by_status
                    .get("version-dependent")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
            )
        ),
        format!(
            "  not-affected:       {}",
            crate::port::required::js_number(
                by_status
                    .get("not-affected")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
            )
        ),
        format!(
            "  no-data:            {}",
            crate::port::required::js_number(
                by_status
                    .get("no-data")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
            )
        ),
    ];
    if let Some(blocked) = summary.get("blocked").and_then(Value::as_array)
        && !blocked.is_empty()
    {
        lines.push(String::new());
        lines.push("Blocked packages:".to_owned());
        for item in blocked {
            let severity = item
                .get("severity")
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
                .map(|text| format!(" ({text})"))
                .unwrap_or_default();
            let rule_ids = item
                .get("ruleIds")
                .and_then(Value::as_array)
                .map(|ids| {
                    ids.iter()
                        .map(|id| crate::port::required::js_string(Some(id)))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            lines.push(format!(
                "  {} x{}{severity}: {rule_ids}",
                string_field(item, "purl"),
                crate::port::required::js_number(
                    item.get("count").and_then(Value::as_f64).unwrap_or(0.0)
                )
            ));
        }
    }
    let skipped = summary.get("skipped").cloned().unwrap_or(number(0.0));
    if skipped.as_f64().unwrap_or(0.0) > 0.0 {
        lines.push(String::new());
        lines.push(format!("Skipped {}.", lines_suffix(&skipped)));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn paths_and_text_match_the_baseline() {
        assert_eq!(
            usage_log_path(Some(&json!({"OFFING_USAGE_LOG": "off"}))).unwrap(),
            None
        );
        assert_eq!(
            usage_log_path(Some(&json!({"OFFING_USAGE_LOG": " /tmp/x.jsonl "}))).unwrap(),
            Some("/tmp/x.jsonl".to_owned())
        );
        let summary = json!({
            "schemaVersion": "offing.usage.v1", "file": "/tmp/usage.jsonl", "checks": 3,
            "firstAt": "2026-10-01T00:00:00.000Z", "lastAt": "2026-10-02T00:00:00.000Z",
            "byStatus": {"affected": 2, "version-dependent": 1, "not-affected": 0, "no-data": 0},
            "blocked": [{"purl": "pkg:npm/x", "count": 2, "severity": "high", "ruleIds": ["npm.a", "npm.b"]}],
            "skipped": 1
        });
        assert_eq!(
            render_usage_text(&summary).unwrap(),
            "Offing usage from /tmp/usage.jsonl\nChecks: 3 (2026-10-01T00:00:00.000Z to 2026-10-02T00:00:00.000Z)\n  blocked (affected): 2\n  version-dependent:  1\n  not-affected:       0\n  no-data:            0\n\nBlocked packages:\n  pkg:npm/x x2 (high): npm.a, npm.b\n\nSkipped 1 unreadable line."
        );
    }

    #[test]
    fn documents_lone_surrogates_and_orders_non_ascii_purls() {
        // v0.1.9 JSON.parse preserves "pkg:npm/\ud800" and "r\ud800" in the usage summary.
        let parsed = parse_entry(
            r#"{"at":"2026-10-01T00:00:00.000Z","purl":"pkg:npm/\ud800","status":"affected","ruleIds":["r\ud800"]}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(parsed["purl"], "pkg:npm/\u{FFFD}");
        assert_eq!(parsed["ruleIds"][0], "r\u{FFFD}");

        let mut purls = ["pkg:npm/z", "pkg:npm/ä", "pkg:npm/a", "pkg:npm/é"];
        purls.sort_by(|left, right| crate::port::collation::locale_compare(left, right));
        assert_eq!(purls, ["pkg:npm/a", "pkg:npm/ä", "pkg:npm/é", "pkg:npm/z"]);
    }
}
