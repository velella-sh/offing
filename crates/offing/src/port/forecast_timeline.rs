//! Port of `src/forecast-timeline.ts`.

use std::collections::HashMap;

use serde_json::{Map, Value};
use velella_ebb::validate::js::locale_compare;

use crate::port::required::{CoreResult, JsError, js_number, js_string, required};

const DEFAULT_WIDTH: f64 = 80.0;
const LABEL: f64 = 7.0;
const GAP: &str = "  ";
const DIM: &str = "\u{1b}[2m";
const GREEN: &str = "\u{1b}[32m";
const YELLOW: &str = "\u{1b}[33m";
const RESET: &str = "\u{1b}[0m";

fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    let code = error.code.as_str();
    let name = match code {
        "invalid-version" => "VersError",
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(code)
}

fn number_value(value: f64) -> Value {
    velella_ebb::validate::js::number(value)
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|number| number != 0.0 && !number.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn number_field(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

/// ```typescript
/// forecastBuckets(forecast: Forecast, predictions: readonly ForecastPrediction[] = []): ForecastBucket[]
/// ```
pub fn forecast_buckets(forecast: &Value, predictions: Option<&[Value]>) -> CoreResult<Vec<Value>> {
    let months = number_field(forecast.get("months"));
    let today = required(
        forecast.get("today").and_then(Value::as_str),
        "the forecast start date",
    )?;
    let until = required(
        forecast.get("until").and_then(Value::as_str),
        "the forecast end date",
    )?;
    let cutoffs: Vec<f64> = [3.0, 6.0, 12.0]
        .into_iter()
        .filter(|cutoff| *cutoff < months)
        .collect();
    let mut horizons = cutoffs.clone();
    horizons.push(months);
    let mut ends: Vec<String> = Vec::with_capacity(horizons.len());
    for cutoff in &cutoffs {
        ends.push(velella_ebb::forecast::add_months(today, *cutoff).map_err(ebb_error)?);
    }
    ends.push(until.to_owned());

    let mut grouped: Vec<Vec<Value>> = horizons.iter().map(|_| Vec::new()).collect();
    let mut events: Vec<Value> = Vec::new();
    if let Some(groups) = forecast.get("groups").and_then(Value::as_array) {
        for group in groups {
            if let Some(list) = group.get("events").and_then(Value::as_array) {
                events.extend(list.iter().cloned());
            }
        }
    }
    events.sort_by(|left, right| {
        locale_compare(string_field(left, "date"), string_field(right, "date")).then_with(|| {
            locale_compare(string_field(left, "ruleId"), string_field(right, "ruleId"))
        })
    });
    for event in events {
        let date = string_field(&event, "date");
        if let Some(index) = ends.iter().position(|end| date <= end.as_str()) {
            grouped[index].push(event);
        }
    }

    let mut estimates: Vec<Vec<Value>> = horizons.iter().map(|_| Vec::new()).collect();
    if let Some(predictions) = predictions {
        for prediction in predictions {
            let date = string_field(prediction, "date");
            if let Some(index) = ends.iter().position(|end| date <= end.as_str()) {
                estimates[index].push(prediction.clone());
            }
        }
    }

    let mut buckets = Vec::with_capacity(horizons.len());
    for (index, to) in horizons.iter().enumerate() {
        let all = &grouped[index];
        let affecting: Vec<Value> = all
            .iter()
            .filter(|event| {
                event
                    .get("findings")
                    .and_then(Value::as_array)
                    .is_some_and(|findings| !findings.is_empty())
            })
            .cloned()
            .collect();
        let from = if index > 0 { cutoffs[index - 1] } else { 0.0 };
        let bucket_predictions = &estimates[index];
        let mut bucket = Map::new();
        bucket.insert("from".into(), number_value(from));
        bucket.insert("to".into(), number_value(*to));
        bucket.insert(
            "until".into(),
            Value::String(required(
                ends.get(index).cloned(),
                "the last day of a forecast bucket",
            )?),
        );
        bucket.insert(
            "label".into(),
            Value::String(format!("{}-{} months", js_number(from), js_number(*to))),
        );
        bucket.insert("total".into(), number_value(all.len() as f64));
        bucket.insert("affecting".into(), number_value(affecting.len() as f64));
        bucket.insert("events".into(), Value::Array(affecting));
        if !bucket_predictions.is_empty() {
            bucket.insert(
                "predictions".into(),
                Value::Array(bucket_predictions.clone()),
            );
        }
        buckets.push(Value::Object(bucket));
    }
    Ok(buckets)
}

/// ```typescript
/// plural(count: number, noun: string): string
/// ```
pub fn plural(count: f64, noun: &str) -> CoreResult<String> {
    Ok(format!(
        "{} {}{}",
        js_number(count),
        noun,
        if count == 1.0 { "" } else { "s" }
    ))
}

fn js_number_parse(text: &str) -> f64 {
    let trimmed = crate::port::required::js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    if trimmed == "Infinity" || trimmed == "+Infinity" {
        return f64::INFINITY;
    }
    if trimmed == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

fn date_slice(date: &str, start: usize, end: Option<usize>) -> String {
    let units: Vec<u16> = date.encode_utf16().collect();
    let end = end.unwrap_or(units.len()).min(units.len());
    if start >= end {
        return String::new();
    }
    String::from_utf16_lossy(&units[start..end])
}

/// ```typescript
/// index(date: string): number
/// ```
pub fn window_months_index(date: &str) -> CoreResult<f64> {
    let year = js_number_parse(&date_slice(date, 0, Some(4)));
    let month = js_number_parse(&date_slice(date, 5, Some(7)));
    Ok(year * 12.0 + month - 1.0)
}

fn pad_start(text: &str, width: usize, fill: char) -> String {
    let length = text.encode_utf16().count();
    if length >= width {
        text.to_owned()
    } else {
        let mut out = String::new();
        for _ in 0..(width - length) {
            out.push(fill);
        }
        out.push_str(text);
        out
    }
}

/// ```typescript
/// windowMonths(from: string, to: string): string[]
/// ```
pub fn window_months(from: &str, to: &str) -> CoreResult<Vec<String>> {
    let start = window_months_index(from)?;
    let last = window_months_index(to)?;
    let mut months = Vec::new();
    let mut month = start;
    while month <= last {
        let year = js_number(month / 12.0);
        // Keep integral arithmetic exact for the 4-digit year prefix.
        let year_text = if !month.is_nan() && !month.is_infinite() {
            format!("{}", (month / 12.0).floor() as i64)
        } else {
            year
        };
        let month_number = month % 12.0 + 1.0;
        let month_text = format!("{}", month_number as i64);
        months.push(format!(
            "{}-{}",
            pad_start(&year_text, 4, '0'),
            pad_start(&month_text, 2, '0')
        ));
        month += 1.0;
    }
    Ok(months)
}

/// ```typescript
/// timelineRows(forecast: TimelineForecast, months: readonly string[]): TimelineRow[]
/// ```
pub fn timeline_rows(forecast: &Value, months: &[String]) -> CoreResult<Vec<Value>> {
    let mut groups: HashMap<String, Vec<Value>> = HashMap::new();
    if let Some(list) = forecast.get("groups").and_then(Value::as_array) {
        for group in list {
            let month = string_field(group, "month").to_owned();
            let events = group
                .get("events")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            groups.insert(month, events);
        }
    }
    let predictions = forecast
        .get("predictions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut rows = Vec::with_capacity(months.len());
    for month in months {
        let events = groups.get(month).map(Vec::as_slice).unwrap_or(&[]);
        let findings: usize = events
            .iter()
            .map(|event| {
                event
                    .get("findings")
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len)
            })
            .sum();
        let matching_predictions: Vec<Value> = predictions
            .iter()
            .filter(|prediction| date_slice(string_field(prediction, "date"), 0, Some(7)) == *month)
            .cloned()
            .collect();
        let mut row = Map::new();
        row.insert("month".into(), Value::String(month.clone()));
        row.insert("events".into(), number_value(events.len() as f64));
        row.insert("findings".into(), number_value(findings as f64));
        row.insert("predictions".into(), Value::Array(matching_predictions));
        rows.push(Value::Object(row));
    }
    Ok(rows)
}

/// ```typescript
/// predictionText({ date, purl, interval, confidence }: ForecastPrediction): string
/// ```
pub fn prediction_text(binding: &Value) -> CoreResult<String> {
    let interval = binding.get("interval").unwrap_or(&Value::Null);
    Ok(format!(
        "{}  {} [predicted, {} confidence, {} to {}]",
        js_string(binding.get("date")),
        js_string(binding.get("purl")),
        js_string(binding.get("confidence")),
        js_string(interval.get("earliest")),
        js_string(interval.get("latest"))
    ))
}

/// ```typescript
/// detailOf(row: TimelineRow): string
/// ```
pub fn detail_of(row: &Value) -> CoreResult<String> {
    if number_field(row.get("events")) == 0.0 {
        return Ok(String::new());
    }
    let findings = if number_field(row.get("findings")) == 0.0 {
        String::new()
    } else {
        format!(
            "{GAP}! {}",
            plural(number_field(row.get("findings")), "finding")?
        )
    };
    Ok(format!(
        "{}{findings}",
        plural(number_field(row.get("events")), "event")?
    ))
}

fn paint(text: &str, sgr: &str, color: bool) -> String {
    if color {
        format!("{sgr}{text}{RESET}")
    } else {
        text.to_owned()
    }
}

/// ```typescript
/// renderForecastTimeline(forecast: TimelineForecast, options: ForecastTimelineOptions = {}): string
/// ```
pub fn render_forecast_timeline(forecast: &Value, options: Option<&Value>) -> CoreResult<String> {
    let today = string_field(forecast, "today");
    let until = string_field(forecast, "until");
    let months = window_months(today, until)?;
    let rows = timeline_rows(forecast, &months)?;
    let empty_message = format!("Nothing reaches a dated end of life between {today} and {until}.");
    let has_predictions = forecast
        .get("predictions")
        .and_then(Value::as_array)
        .is_some_and(|prediction| !prediction.is_empty());
    if (number_field(forecast.get("total")) == 0.0 && !has_predictions) || rows.is_empty() {
        return Ok(empty_message);
    }

    let mut detail_width = 0usize;
    for row in &rows {
        detail_width = detail_width.max(detail_of(row)?.encode_utf16().count());
    }
    let requested = match options.and_then(|value| value.get("width")) {
        None | Some(Value::Null) => DEFAULT_WIDTH,
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    };
    let width = if requested.is_finite() {
        requested.floor()
    } else {
        DEFAULT_WIDTH
    };
    let bar_width = (width - (LABEL + 4.0 + 1.0 + detail_width as f64)).max(1.0);
    let bar_width = bar_width as usize;
    let busiest = rows
        .iter()
        .map(|row| number_field(row.get("events")))
        .fold(f64::NEG_INFINITY, f64::max);
    let color = truthy(options.and_then(|value| value.get("color")));
    let axis = paint(if color { "│" } else { "|" }, DIM, color);

    let mut lines = vec![
        format!(
            "Forecast from {today} to {until} ({} month{})",
            js_string(forecast.get("months")),
            if number_field(forecast.get("months")) == 1.0 {
                ""
            } else {
                "s"
            }
        ),
        String::new(),
    ];
    for row in &rows {
        let month = string_field(row, "month");
        let events = number_field(row.get("events"));
        let findings = number_field(row.get("findings"));
        if events == 0.0 {
            lines.push(format!("{month}{GAP}{axis}"));
        } else {
            let cells = (((events / busiest) * bar_width as f64).round() as usize).max(1);
            let fill = if color { "█" } else { "#" };
            let bar = format!(
                "{}{}",
                paint(&fill.repeat(cells), GREEN, color),
                " ".repeat(bar_width.saturating_sub(cells))
            );
            let marker = if findings == 0.0 {
                String::new()
            } else {
                format!(
                    "{GAP}{}",
                    paint(
                        &format!("! {}", plural(findings, "finding")?),
                        YELLOW,
                        color
                    )
                )
            };
            lines.push(format!(
                "{month}{GAP}{axis}{bar}{GAP}{}{marker}",
                plural(events, "event")?
            ));
        }
        if let Some(predictions) = row.get("predictions").and_then(Value::as_array) {
            for prediction in predictions {
                lines.push(format!("         {}", prediction_text(prediction)?));
            }
        }
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn buckets_are_inclusive_and_sorted() {
        let forecast = json!({
            "today": "2026-10-16",
            "until": "2027-10-16",
            "months": 12,
            "total": 1,
            "groups": [{"month": "2027-01", "events": [
                {"date": "2027-01-16", "ruleId": "b", "findings": []},
                {"date": "2027-01-15", "ruleId": "a", "findings": [{"id": "1", "path": "p", "line": 1}]}
            ]}]
        });
        let buckets = forecast_buckets(&forecast, None).unwrap();
        assert_eq!(buckets[0]["until"], "2027-01-16");
        assert_eq!(buckets[0]["total"], 2);
        assert_eq!(buckets[0]["affecting"], 1);
        assert_eq!(buckets[0]["events"][0]["ruleId"], "a");
        assert_eq!(buckets[0]["predictions"], Value::Null);
        assert!(buckets[0].get("predictions").is_none());
    }

    #[test]
    fn timeline_matches_the_baseline_layout() {
        let forecast = json!({
            "today": "2026-10-16",
            "until": "2027-01-16",
            "months": 3,
            "total": 2,
            "groups": [{"month": "2026-11", "events": [{
                "date": "2026-11-05", "ruleId": "npm.b", "ecosystem": "npm",
                "title": "B", "severity": "high", "source": "https://x",
                "findings": [{"id": "1", "path": "package.json", "line": 1}]
            }]}],
            "predictions": [{
                "date": "2026-12-10", "purl": "pkg:npm/x",
                "interval": {"earliest": "2026-12-01", "latest": "2027-01-01"},
                "confidence": "medium"
            }]
        });
        let rendered = render_forecast_timeline(&forecast, Some(&json!({"width": 40}))).unwrap();
        assert_eq!(
            rendered,
            "Forecast from 2026-10-16 to 2027-01-16 (3 months)\n\n2026-10  |\n2026-11  |########  1 event  ! 1 finding\n2026-12  |\n         2026-12-10  pkg:npm/x [predicted, medium confidence, 2026-12-01 to 2027-01-01]\n2027-01  |"
        );
    }
}
