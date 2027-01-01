//! Port of `src/reporters/shared.ts`.

use std::cmp::Ordering;

use serde_json::{Map, Value};

use crate::port::data_text::EBB_DATA_URL;
use crate::port::i18n::t;
use crate::port::required::{CoreResult, js_number, js_string};
use crate::types::{DataInfo, Finding, Severity, SourceLocation};

pub const REPORTER_API_VERSION: &str = "offing.reporter.v1";

fn js_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn cmp_number(left: &str, right: &str) -> f64 {
    match js_cmp(left, right) {
        Ordering::Less => -1.0,
        Ordering::Equal => 0.0,
        Ordering::Greater => 1.0,
    }
}

/// ```typescript
/// displayLocation(location: SourceLocation): string
/// ```
pub fn display_location(location: &SourceLocation) -> CoreResult<String> {
    let line = location.line.filter(|line| *line != 0.0 && !line.is_nan());
    if let Some(pointer) = location
        .json_pointer
        .as_deref()
        .filter(|pointer| !pointer.is_empty())
        && line.is_none()
    {
        return Ok(format!("{}#{}", location.path, pointer));
    }
    Ok(match line {
        Some(line) => format!("{}:{}", location.path, js_number(line)),
        None => location.path.clone(),
    })
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(left: &str, right: &str) -> CoreResult<f64> {
    Ok(cmp_number(left, right))
}

/// ```typescript
/// findingOrder(left: Finding, right: Finding): number
/// ```
pub fn finding_order(left: &Finding, right: &Finding) -> CoreResult<f64> {
    let by_path = compare(&left.location.path, &right.location.path)?;
    if by_path != 0.0 {
        return Ok(by_path);
    }
    let by_line = left.location.line.unwrap_or(0.0) - right.location.line.unwrap_or(0.0);
    if by_line != 0.0 {
        return Ok(by_line);
    }
    let by_rule = compare(&left.rule_id, &right.rule_id)?;
    if by_rule != 0.0 {
        return Ok(by_rule);
    }
    compare(&left.id, &right.id)
}

fn origin_text(origin: &velella_ebb::types::domain::DataOrigin) -> String {
    serde_json::to_value(origin)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "bundled".into())
}

/// ```typescript
/// describeData(data: DataInfo): string
/// ```
pub fn describe_data(data: &DataInfo) -> CoreResult<String> {
    let age = if data.age_days == 0 {
        t("today", None)
    } else if data.age_days == 1 {
        t("1 day ago", None)
    } else {
        t(
            "{count} days ago",
            Some(&Value::Object(Map::from_iter([(
                "count".into(),
                Value::from(data.age_days),
            )]))),
        )
    };
    let stale = if data.stale {
        format!(", {}", t("stale", None))
    } else {
        String::new()
    };
    let reviewed = t(
        "Data: {source} {version}, evidence reviewed through {date}",
        Some(&Value::Object(Map::from_iter([
            ("source".into(), Value::String(origin_text(&data.source))),
            ("version".into(), Value::String(data.version.clone())),
            ("date".into(), Value::String(data.reviewed_through.clone())),
        ]))),
    );
    Ok(format!("{reviewed} ({age}){stale} — Ebb: {EBB_DATA_URL}"))
}

/// ```typescript
/// severityRank(severity: Severity)
/// ```
pub fn severity_rank(severity: &Severity) -> CoreResult<f64> {
    const VALUES: [Severity; 5] = [
        Severity::Info,
        Severity::Low,
        Severity::Medium,
        Severity::High,
        Severity::Critical,
    ];
    Ok(VALUES
        .iter()
        .position(|value| value == severity)
        .map(|index| index as f64)
        .unwrap_or(-1.0))
}

fn escape_markdown_character(character: char) -> Option<&'static str> {
    match character {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '|' => Some("&#124;"),
        '\\' => Some("&#92;"),
        '`' | '*' | '_' | '{' | '}' | '[' | ']' | '(' | ')' | '#' | '+' | '-' | '.' | '!' => None,
        _ => None,
    }
}

fn needs_escape(character: char) -> bool {
    matches!(
        character,
        '&' | '<'
            | '>'
            | '|'
            | '\\'
            | '`'
            | '*'
            | '_'
            | '{'
            | '}'
            | '['
            | ']'
            | '('
            | ')'
            | '#'
            | '+'
            | '-'
            | '.'
            | '!'
    )
}

fn escape_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for character in line.chars() {
        if needs_escape(character) {
            match escape_markdown_character(character) {
                Some(value) => out.push_str(value),
                None => {
                    out.push('\\');
                    out.push(character);
                }
            }
        } else {
            out.push(character);
        }
    }
    out
}

/// ```typescript
/// escapeMarkdown(value: string | number): string
/// ```
pub fn escape_markdown(value: &Value) -> CoreResult<String> {
    let text = match value {
        Value::Number(number) => js_number(number.as_f64().unwrap_or(f64::NAN)),
        other => js_string(Some(other)),
    };
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    Ok(normalized
        .split('\n')
        .map(escape_line)
        .collect::<Vec<_>>()
        .join("<br>"))
}
