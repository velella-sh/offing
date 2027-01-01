//! Port of `src/forecast-ics.ts`.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::port::required::{CoreResult, JsError, js_number, js_string};

fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    JsError::new("EbbError", error.message).with_code(error.code.as_str())
}

fn add_days(date: &str, days: f64) -> CoreResult<String> {
    velella_ebb::forecast::add_days(date, days).map_err(ebb_error)
}

fn is_escape_target(character: char) -> bool {
    character == '\\' || character == ',' || character == ';' || character.is_control()
}

/// ```typescript
/// escapeText(text: string): string
/// ```
pub fn escape_text(text: &str) -> CoreResult<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\r' && chars.peek() == Some(&'\n') {
            chars.next();
            out.push_str("\\n");
            continue;
        }
        if !is_escape_target(character) {
            out.push(character);
            continue;
        }
        match character {
            '\\' | ',' | ';' => {
                out.push('\\');
                out.push(character);
            }
            '\r' | '\n' => out.push_str("\\n"),
            '\t' => out.push('\t'),
            _ => out.push('\u{fffd}'),
        }
    }
    Ok(out)
}

/// ```typescript
/// foldLine(line: string): string
/// ```
pub fn fold_line(line: &str) -> CoreResult<String> {
    let mut folded = String::new();
    let mut bytes = 0usize;
    for character in line.chars() {
        let length = character.len_utf8();
        if bytes + length > 75 {
            folded.push_str("\r\n ");
            bytes = 1;
        }
        folded.push(character);
        bytes += length;
    }
    Ok(folded)
}

/// ```typescript
/// calendarDate(date: string): string
/// ```
pub fn calendar_date(date: &str) -> CoreResult<String> {
    Ok(date.replace('-', ""))
}

fn path_line(finding: &Value) -> String {
    let path = finding
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    match finding.get("line") {
        Some(Value::Number(_)) => format!("{path}:{}", js_string(finding.get("line"))),
        _ => path,
    }
}

fn event_description_values(
    event: &Value,
    replacements: &HashMap<String, String>,
) -> CoreResult<String> {
    let mut locations = Vec::new();
    let mut seen_locations = HashSet::new();
    let mut suggestions = Vec::new();
    let mut seen_suggestions = HashSet::new();
    if let Some(findings) = event.get("findings").and_then(Value::as_array) {
        for finding in findings {
            let location = path_line(finding);
            if seen_locations.insert(location.clone()) {
                locations.push(location);
            }
            if let Some(id) = finding.get("id").and_then(Value::as_str)
                && let Some(replacement) = replacements.get(id)
                && seen_suggestions.insert(replacement.clone())
            {
                suggestions.push(replacement.clone());
            }
        }
    }
    let mut lines = vec!["Affected files:".to_owned()];
    lines.extend(locations);
    for replacement in suggestions {
        lines.push(format!("Replacement: {replacement}"));
    }
    if let Some(source) = event.get("source").and_then(Value::as_str)
        && !source.is_empty()
    {
        lines.push(format!("Source: {source}"));
    }
    Ok(lines.join("\n"))
}

/// ```typescript
/// eventLines(event: CalendarDeadline, today: string): string[]
/// ```
pub fn event_lines(event: &Value, today: &str) -> CoreResult<Vec<String>> {
    let title = escape_text(event.get("title").and_then(Value::as_str).unwrap_or(""))?;
    let uid = escape_text(event.get("uid").and_then(Value::as_str).unwrap_or(""))?;
    let date = event.get("date").and_then(Value::as_str).unwrap_or("");
    let description = escape_text(
        event
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or(""),
    )?;
    let mut lines = vec![
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{uid}"),
        format!("DTSTAMP:{}T000000Z", calendar_date(today)?),
        format!("DTSTART;VALUE=DATE:{}", calendar_date(date)?),
        format!("SUMMARY:{title}"),
        format!("DESCRIPTION:{description}"),
    ];
    if event.get("tentative").and_then(Value::as_bool) == Some(true) {
        lines.push("STATUS:TENTATIVE".into());
        lines.push("END:VEVENT".into());
        return Ok(lines);
    }
    for days in [90.0, 30.0] {
        if add_days(date, -days)?.as_str() < today {
            continue;
        }
        lines.push("BEGIN:VALARM".into());
        lines.push("ACTION:DISPLAY".into());
        lines.push(format!("TRIGGER:-P{}D", js_number(days)));
        lines.push(format!("DESCRIPTION:{title}"));
        lines.push("END:VALARM".into());
    }
    lines.push("END:VEVENT".into());
    Ok(lines)
}

const EMPTY_CALENDAR_COMPONENT: [&str; 8] = [
    "BEGIN:VTIMEZONE",
    "TZID:Etc/UTC",
    "BEGIN:STANDARD",
    "DTSTART:19700101T000000",
    "TZOFFSETFROM:+0000",
    "TZOFFSETTO:+0000",
    "END:STANDARD",
    "END:VTIMEZONE",
];

fn empty_calendar_component() -> Vec<String> {
    EMPTY_CALENDAR_COMPONENT
        .iter()
        .map(|line| (*line).to_owned())
        .collect()
}

fn predicted_deadline(prediction: &Value) -> Value {
    let purl = prediction.get("purl").and_then(Value::as_str).unwrap_or("");
    let date = prediction.get("date").and_then(Value::as_str).unwrap_or("");
    let confidence = prediction
        .get("confidence")
        .and_then(Value::as_str)
        .unwrap_or("");
    let interval = prediction.get("interval").unwrap_or(&Value::Null);
    let earliest = interval
        .get("earliest")
        .and_then(Value::as_str)
        .unwrap_or("");
    let latest = interval.get("latest").and_then(Value::as_str).unwrap_or("");
    serde_json::json!({
        "uid": format!("predicted-{purl}@offing"),
        "date": date,
        "title": format!("Predicted end of life: {purl}"),
        "description": format!("Confidence: {confidence}\nEstimated range: {earliest} to {latest}"),
        "tentative": true,
    })
}

/// ```typescript
/// renderForecastIcs(forecast: Forecast & { predictions?: readonly ForecastPrediction[] }, findings: readonly Pick<Finding, "id" | "replacement">[] = []): string
/// ```
pub fn render_forecast_ics(forecast: &Value, findings: Option<&[Value]>) -> CoreResult<String> {
    let mut replacements = HashMap::new();
    for finding in findings.unwrap_or(&[]) {
        if let Some(replacement) = finding.get("replacement").and_then(Value::as_str)
            && !replacement.is_empty()
            && let Some(id) = finding.get("id").and_then(Value::as_str)
        {
            replacements.insert(id.to_owned(), replacement.to_owned());
        }
    }
    let mut deadlines = Vec::new();
    if let Some(groups) = forecast.get("groups").and_then(Value::as_array) {
        for group in groups {
            let Some(events) = group.get("events").and_then(Value::as_array) else {
                continue;
            };
            for event in events {
                let has_findings = event
                    .get("findings")
                    .and_then(Value::as_array)
                    .is_some_and(|findings| !findings.is_empty());
                if !has_findings {
                    continue;
                }
                let rule_id = event.get("ruleId").and_then(Value::as_str).unwrap_or("");
                let date = event.get("date").and_then(Value::as_str).unwrap_or("");
                deadlines.push(serde_json::json!({
                    "uid": format!("{rule_id}-{date}@offing"),
                    "date": date,
                    "title": event.get("title").and_then(Value::as_str).unwrap_or(""),
                    "description": event_description_values(event, &replacements)?,
                }));
            }
        }
    }
    if let Some(predictions) = forecast.get("predictions").and_then(Value::as_array) {
        deadlines.extend(predictions.iter().map(predicted_deadline));
    }
    let today = forecast.get("today").and_then(Value::as_str).unwrap_or("");
    render_deadline_calendar(today, &deadlines)
}

/// ```typescript
/// renderDeadlineCalendar(today: string, deadlines: readonly CalendarDeadline[]): string
/// ```
pub fn render_deadline_calendar(today: &str, deadlines: &[Value]) -> CoreResult<String> {
    let mut events = Vec::new();
    for deadline in deadlines {
        events.extend(event_lines(deadline, today)?);
    }
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".into(),
        "PRODID:-//Velella//Offing Forecast//EN".into(),
    ];
    if events.is_empty() {
        lines.extend(empty_calendar_component());
    } else {
        lines.extend(events);
    }
    lines.push("END:VCALENDAR".into());
    lines.push(String::new());
    let folded = lines
        .iter()
        .map(|line| fold_line(line))
        .collect::<CoreResult<Vec<_>>>()?;
    Ok(folded.join("\r\n"))
}
