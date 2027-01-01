//! Port of `src/mermaid.ts`.

use std::cmp::Ordering;
use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError, required};
use crate::types::ScanResult;

/// The most support-window bars a chart draws. The rest are counted in the line below it.
pub const MERMAID_MAX_BARS: usize = 40;

fn js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{000b}' | '\u{000c}' | '\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn collapse_whitespace(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut pending_space = false;
    for character in value.chars() {
        if js_space(character) {
            pending_space = true;
        } else {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(character);
        }
    }
    out
}

/// ```typescript
/// escapeMermaid(value: string): string
/// ```
pub fn escape_mermaid(value: &str) -> CoreResult<String> {
    let collapsed = collapse_whitespace(value);
    let mut out = String::with_capacity(collapsed.len());
    for character in collapsed.chars() {
        match character {
            '#' => out.push_str("#35;"),
            ':' => out.push_str("#58;"),
            ';' => out.push_str("#59;"),
            other => out.push(other),
        }
    }
    Ok(out)
}

/// ```typescript
/// escapeMermaidLabel(value: string): string
/// ```
pub fn escape_mermaid_label(value: &str) -> CoreResult<String> {
    let escaped = escape_mermaid(value)?;
    let mut out = String::with_capacity(escaped.len());
    for character in escaped.chars() {
        match character {
            '"' => out.push_str("#34;"),
            '<' => out.push_str("#60;"),
            '>' => out.push_str("#62;"),
            '&' => out.push_str("#38;"),
            other => out.push(other),
        }
    }
    Ok(out)
}

fn js_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// ```typescript
/// compare(left: string, right: string): number
/// ```
pub fn compare(left: &str, right: &str) -> CoreResult<f64> {
    Ok(match js_cmp(left, right) {
        Ordering::Less => -1.0,
        Ordering::Equal => 0.0,
        Ordering::Greater => 1.0,
    })
}

fn text_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

struct SupportWindow {
    ecosystem: String,
    subject: String,
    deadline: String,
}

fn parse_window(value: &Value) -> SupportWindow {
    SupportWindow {
        ecosystem: text_field(value, "ecosystem").to_owned(),
        subject: text_field(value, "subject").to_owned(),
        deadline: text_field(value, "deadline").to_owned(),
    }
}

/// ```typescript
/// chart(windows: readonly SupportWindow[], asOf: string): string
/// ```
pub fn chart(windows: &[Value], as_of: &str) -> CoreResult<String> {
    let mut ordered: Vec<SupportWindow> = windows.iter().map(parse_window).collect();
    ordered.sort_by(|left, right| {
        js_cmp(&left.ecosystem, &right.ecosystem)
            .then_with(|| js_cmp(&left.deadline, &right.deadline))
            .then_with(|| js_cmp(&left.subject, &right.subject))
    });
    let shown = &ordered[..ordered.len().min(MERMAID_MAX_BARS)];
    let critical_from = velella_ebb::forecast::add_days(as_of, 30.0)
        .map_err(|error| JsError::error(error.message))?;
    let mut lines = vec![
        "```mermaid".to_owned(),
        "gantt".to_owned(),
        "    title Offing support windows".to_owned(),
        "    dateFormat YYYY-MM-DD".to_owned(),
        "    axisFormat %Y-%m".to_owned(),
        "    todayMarker off".to_owned(),
    ];
    let mut ecosystems: Vec<&str> = Vec::new();
    let mut seen = HashSet::new();
    for window in shown {
        if seen.insert(window.ecosystem.as_str()) {
            ecosystems.push(window.ecosystem.as_str());
        }
    }
    let mut index = 0usize;
    for ecosystem in ecosystems {
        lines.push(String::new());
        let escaped = escape_mermaid(ecosystem)?;
        lines.push(format!(
            "    section {}",
            if escaped.is_empty() {
                "other"
            } else {
                &escaped
            }
        ));
        for window in shown.iter().filter(|window| window.ecosystem == ecosystem) {
            let subject = escape_mermaid(&window.subject)?;
            let id = format!("bar{index}");
            index += 1;
            if js_cmp(&window.deadline, as_of) != Ordering::Greater {
                lines.push(format!(
                    "    {subject} :crit, milestone, {id}, {}, 0d",
                    window.deadline
                ));
            } else {
                let critical = js_cmp(&window.deadline, &critical_from) == Ordering::Less;
                lines.push(format!(
                    "    {subject} :{}{id}, {as_of}, {}",
                    if critical { "crit, " } else { "" },
                    window.deadline
                ));
            }
        }
    }
    lines.push(String::new());
    lines.push("    section today".to_owned());
    lines.push(format!(
        "    today {as_of} : milestone, marker, {as_of}, 0d"
    ));
    lines.push("```".to_owned());
    let omitted = ordered.len() - shown.len();
    if omitted > 0 {
        lines.push(format!("and {omitted} more"));
    }
    Ok(lines.join("\n"))
}

fn scan_windows_from_findings<'a>(
    findings: impl Iterator<Item = (&'a str, &'a str, &'a str, Option<&'a str>)>,
) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut windows = Vec::new();
    for (rule_id, detector, title, deadline) in findings {
        let Some(deadline) = deadline else {
            continue;
        };
        if !seen.insert(rule_id) {
            continue;
        }
        let ecosystem = match rule_id.find('.') {
            Some(separator) => &rule_id[..separator],
            None => detector,
        };
        let mut window = Map::new();
        window.insert("ecosystem".into(), Value::String(ecosystem.to_owned()));
        window.insert("subject".into(), Value::String(title.to_owned()));
        window.insert("deadline".into(), Value::String(deadline.to_owned()));
        windows.push(Value::Object(window));
    }
    windows
}

/// ```typescript
/// renderScanMermaid(result: ScanResult, asOf: string): string
/// ```
pub fn render_scan_mermaid(result: &ScanResult, as_of: &str) -> CoreResult<String> {
    let windows = scan_windows_from_findings(result.findings.iter().map(|finding| {
        (
            finding.rule_id.as_str(),
            finding.detector.as_str(),
            finding.title.as_str(),
            finding.deadline.as_deref(),
        )
    }));
    chart(&windows, as_of)
}

/// ```typescript
/// renderForecastMermaid(forecast: Forecast): string
/// ```
pub fn render_forecast_mermaid(forecast: &Value) -> CoreResult<String> {
    let mut windows = Vec::new();
    if let Some(groups) = forecast.get("groups").and_then(Value::as_array) {
        for group in groups {
            if let Some(events) = group.get("events").and_then(Value::as_array) {
                for event in events {
                    let mut window = Map::new();
                    window.insert(
                        "ecosystem".into(),
                        Value::String(text_field(event, "ecosystem").to_owned()),
                    );
                    window.insert(
                        "subject".into(),
                        Value::String(text_field(event, "title").to_owned()),
                    );
                    window.insert(
                        "deadline".into(),
                        Value::String(text_field(event, "date").to_owned()),
                    );
                    windows.push(Value::Object(window));
                }
            }
        }
    }
    chart(&windows, text_field(forecast, "today"))
}

/// ```typescript
/// render(result, options = {})
/// ```
pub fn render(result: &Value, options: Option<&Value>) -> CoreResult<Value> {
    let as_of = options
        .and_then(|value| value.get("asOf"))
        .and_then(Value::as_str);
    let as_of = required(as_of, "mermaid asOf")?;
    let findings = result
        .get("findings")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let windows = scan_windows_from_findings(findings.iter().map(|finding| {
        (
            text_field(finding, "ruleId"),
            text_field(finding, "detector"),
            text_field(finding, "title"),
            finding.get("deadline").and_then(Value::as_str),
        )
    }));
    Ok(Value::String(chart(&windows, as_of)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn escapes_and_draws_a_gantt_chart() {
        assert_eq!(
            escape_mermaid(" a:b#c;d  e ").unwrap(),
            "a#58;b#35;c#59;d e"
        );
        assert_eq!(escape_mermaid_label("a<b>c&d").unwrap(), "a#60;b#62;c#38;d");
        let forecast = json!({
            "today": "2026-10-01",
            "groups": [{"month": "2026-10", "events": [
                {"date": "2026-10-01", "title": "Now", "ecosystem": "npm"},
                {"date": "2026-10-10", "title": "Soon", "ecosystem": "npm"}
            ]}]
        });
        assert_eq!(
            render_forecast_mermaid(&forecast).unwrap(),
            "```mermaid\ngantt\n    title Offing support windows\n    dateFormat YYYY-MM-DD\n    axisFormat %Y-%m\n    todayMarker off\n\n    section npm\n    Now :crit, milestone, bar0, 2026-10-01, 0d\n    Soon :crit, bar1, 2026-10-01, 2026-10-10\n\n    section today\n    today 2026-10-01 : milestone, marker, 2026-10-01, 0d\n```"
        );
    }
}
