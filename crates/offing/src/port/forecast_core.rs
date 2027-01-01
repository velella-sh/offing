//! Port of `src/forecast-core.ts`.

use serde_json::{Map, Value};
use velella_ebb::purl::parse_purl;
use velella_ebb::types::domain::{LifecycleFinding, LifecycleScan};
use velella_ebb::types::registry::RegistryRule;

use crate::port::forecast_timeline::{forecast_buckets, prediction_text};
use crate::port::forecast_version::forecast_version;
use crate::port::required::{CoreResult, JsError, js_number, js_string};
use crate::types::{SourceLocation, UnclassifiedReference};

const EBB_NEW_PRODUCT_FORM: &str = "https://github.com/velella-sh/ebb/issues/new";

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

fn normalize_numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            let Some(float) = number.as_f64() else {
                return Value::Number(number);
            };
            if float.fract() == 0.0 && float.abs() <= 9_007_199_254_740_992.0 {
                Value::from(float as i64)
            } else {
                Value::Number(number)
            }
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize_numbers).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize_numbers(item)))
                .collect(),
        ),
        other => other,
    }
}

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn number_field(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn ensure_key(map: &mut Map<String, Value>, key: &str, fallback: Value) {
    if !map.contains_key(key) {
        map.insert(key.to_owned(), fallback);
    }
}

fn fill_finding_defaults(value: Value) -> Value {
    let Value::Object(mut map) = value else {
        return value;
    };
    ensure_key(&mut map, "id", Value::String(String::new()));
    ensure_key(&mut map, "ruleId", Value::String(String::new()));
    ensure_key(&mut map, "detector", Value::String(String::new()));
    ensure_key(&mut map, "title", Value::String(String::new()));
    ensure_key(&mut map, "summary", Value::String(String::new()));
    ensure_key(&mut map, "severity", Value::String("info".into()));
    if !map.contains_key("location") {
        map.insert(
            "location".into(),
            Value::Object(Map::from_iter([(
                "path".into(),
                Value::String(String::new()),
            )])),
        );
    } else if let Some(Value::Object(location)) = map.get_mut("location") {
        ensure_key(location, "path", Value::String(String::new()));
    }
    ensure_key(&mut map, "sources", Value::Array(Vec::new()));
    Value::Object(map)
}

fn fill_rule_defaults(value: &Value) -> Value {
    let mut map = value.as_object().cloned().unwrap_or_default();
    ensure_key(&mut map, "id", Value::String(String::new()));
    ensure_key(&mut map, "ecosystem", Value::String(String::new()));
    ensure_key(&mut map, "purl", Value::String(String::new()));
    ensure_key(&mut map, "vers", Value::String(String::new()));
    ensure_key(&mut map, "event", Value::String("end-of-life".into()));
    ensure_key(&mut map, "title", Value::String(String::new()));
    ensure_key(&mut map, "summary", Value::String(String::new()));
    ensure_key(&mut map, "severity", Value::String("info".into()));
    ensure_key(&mut map, "sources", Value::Array(Vec::new()));
    let provenance = map
        .entry("provenance".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(provenance) = provenance {
        ensure_key(provenance, "observedAt", Value::String(String::new()));
        ensure_key(provenance, "reviewedAt", Value::String(String::new()));
        ensure_key(provenance, "reviewer", Value::String(String::new()));
        ensure_key(provenance, "method", Value::String("manual".into()));
    } else {
        *provenance = Value::Object(Map::from_iter([
            ("observedAt".into(), Value::String(String::new())),
            ("reviewedAt".into(), Value::String(String::new())),
            ("reviewer".into(), Value::String(String::new())),
            ("method".into(), Value::String("manual".into())),
        ]));
    }
    Value::Object(map)
}

fn parse_scanned_scan(scan: &Value) -> CoreResult<LifecycleScan> {
    let root = string_field(scan, "root").to_owned();
    let mut findings = Vec::new();
    if let Some(items) = scan.get("findings").and_then(Value::as_array) {
        for finding in items {
            let mut value = finding.clone();
            if let Some(version) = forecast_version(finding)?
                && let Value::Object(map) = &mut value
            {
                map.insert("version".into(), Value::String(version));
            }
            let filled = fill_finding_defaults(value);
            let typed: LifecycleFinding = serde_json::from_value(filled)
                .map_err(|error| JsError::type_error(error.to_string()))?;
            findings.push(typed);
        }
    }
    Ok(LifecycleScan { root, findings })
}

fn parse_rules(rules: &[Value]) -> CoreResult<Vec<RegistryRule>> {
    let mut parsed = Vec::with_capacity(rules.len());
    for rule in rules {
        let filled = fill_rule_defaults(rule);
        let typed: RegistryRule = serde_json::from_value(filled)
            .map_err(|error| JsError::type_error(error.to_string()))?;
        parsed.push(typed);
    }
    Ok(parsed)
}

fn no_data_value(entries: &[UnclassifiedReference]) -> CoreResult<Vec<Value>> {
    let mut values = Vec::with_capacity(entries.len());
    for entry in entries {
        let value =
            serde_json::to_value(entry).map_err(|error| JsError::error(error.to_string()))?;
        values.push(normalize_numbers(value));
    }
    Ok(values)
}

/// ```typescript
/// buildForecastReport(scan: LifecycleScan, rules: readonly RegistryV2Rule[], today: string, months: number, noData: UnclassifiedReference[], predictions: readonly ForecastPrediction[] = []): RepositoryForecast
/// ```
pub fn build_forecast_report(
    scan: &Value,
    rules: &[Value],
    today: &str,
    months: f64,
    no_data: &[UnclassifiedReference],
    predictions: Option<&[Value]>,
) -> CoreResult<Value> {
    let lifecycle = parse_scanned_scan(scan)?;
    let typed_rules = parse_rules(rules)?;
    let built =
        velella_ebb::forecast::build_forecast(&lifecycle, &typed_rules, today, Some(months))
            .map_err(ebb_error)?;
    let until = string_field(&built, "until").to_owned();
    let in_window: Vec<Value> = predictions
        .unwrap_or(&[])
        .iter()
        .filter(|prediction| {
            let date = string_field(prediction, "date");
            date >= today && date <= until.as_str()
        })
        .cloned()
        .collect();
    let buckets = forecast_buckets(&built, Some(&in_window))?;
    let groups = built
        .get("groups")
        .cloned()
        .unwrap_or(Value::Array(Vec::new()));
    let affecting = built.get("affecting").cloned().unwrap_or(number_value(0.0));
    let total = built.get("total").cloned().unwrap_or(number_value(0.0));
    let no_data = no_data_value(no_data)?;

    let mut head = Map::new();
    if let Value::Object(map) = &built {
        for (key, value) in map {
            if matches!(key.as_str(), "groups" | "affecting" | "total") {
                continue;
            }
            head.insert(key.clone(), value.clone());
        }
    }
    head.insert("buckets".into(), Value::Array(buckets));
    head.insert("groups".into(), groups);
    head.insert("affecting".into(), affecting);
    head.insert("total".into(), total);
    head.insert("noData".into(), Value::Array(no_data));
    if !in_window.is_empty() {
        head.insert("predictions".into(), Value::Array(in_window));
    }
    Ok(normalize_numbers(Value::Object(head)))
}

/// ```typescript
/// forecastWeather(events: readonly ForecastEvent[], hasNoData: boolean): "clear" | "cloudy" | "storm"
/// ```
pub fn forecast_weather(events: &[Value], has_no_data: bool) -> CoreResult<String> {
    let storm = events
        .iter()
        .any(|event| matches!(string_field(event, "severity"), "high" | "critical"));
    Ok(if storm {
        "storm".to_owned()
    } else if !events.is_empty() || has_no_data {
        "cloudy".to_owned()
    } else {
        "clear".to_owned()
    })
}

/// ```typescript
/// singleLine(text: string): string
/// ```
pub fn single_line(text: &str) -> CoreResult<String> {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_control() || matches!(character, '\u{2028}' | '\u{2029}') {
            out.push_str(&format!("\\u{:04x}", character as u32));
        } else {
            out.push(character);
        }
    }
    Ok(out)
}

fn source_location_from_value(value: &Value) -> SourceLocation {
    SourceLocation {
        path: string_field(value, "path").to_owned(),
        line: value.get("line").and_then(Value::as_f64),
        column: value.get("column").and_then(Value::as_f64),
        json_pointer: value
            .get("jsonPointer")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

/// ```typescript
/// locationText({ path, line }: SourceLocation): string
/// ```
pub fn location_text(binding: &SourceLocation) -> CoreResult<String> {
    let path = single_line(&binding.path)?;
    Ok(match binding.line {
        Some(line) => format!("{path}:{}", js_number(line)),
        None => path,
    })
}

fn ebb_product_parts(component: &str, reference: &str) -> CoreResult<Value> {
    let candidate = if component.starts_with("pkg:") {
        Some(component)
    } else if reference.starts_with("pkg:") {
        Some(reference)
    } else {
        None
    };
    let Some(candidate) = candidate else {
        return Ok(Value::Object(Map::from_iter([(
            "name".into(),
            Value::String(component.to_owned()),
        )])));
    };
    match parse_purl(candidate).and_then(|parsed| {
        let name = match &parsed.namespace {
            Some(namespace) => format!("{namespace}/{}", parsed.name),
            None => parsed.name.clone(),
        };
        let identity = velella_ebb::purl::identity_of(&parsed)?;
        Ok((name, identity))
    }) {
        Ok((name, identity)) => {
            let mut product = Map::new();
            product.insert("name".into(), Value::String(name));
            product.insert("purl".into(), Value::String(identity));
            Ok(Value::Object(product))
        }
        Err(_) => Ok(Value::Object(Map::from_iter([(
            "name".into(),
            Value::String(component.to_owned()),
        )]))),
    }
}

/// ```typescript
/// ebbProduct({ component, reference }: UnclassifiedReference): { name: string; purl?: string }
/// ```
pub fn ebb_product(binding: &UnclassifiedReference) -> CoreResult<Value> {
    ebb_product_parts(&binding.component, &binding.reference)
}

fn form_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b' ' => out.push('+'),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(*byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn ebb_request_url_parts(component: &str, reference: &str) -> CoreResult<String> {
    let product = ebb_product_parts(component, reference)?;
    let name = string_field(&product, "name");
    let mut query = format!(
        "template={}&title={}",
        form_encode("new-product.yml"),
        form_encode(&format!("data: add {name}"))
    );
    if let Some(purl) = product.get("purl").and_then(Value::as_str) {
        query.push_str("&purl=");
        query.push_str(&form_encode(purl));
    }
    Ok(format!("{EBB_NEW_PRODUCT_FORM}?{query}"))
}

/// ```typescript
/// ebbRequestUrl(entry: UnclassifiedReference): string
/// ```
pub fn ebb_request_url(entry: &UnclassifiedReference) -> CoreResult<String> {
    ebb_request_url_parts(&entry.component, &entry.reference)
}

/// ```typescript
/// renderForecastText(forecast: RepositoryForecast): string
/// ```
pub fn render_forecast_text(forecast: &Value) -> CoreResult<String> {
    let buckets = forecast
        .get("buckets")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let first_events = buckets
        .first()
        .and_then(|bucket| bucket.get("events"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let no_data = forecast
        .get("noData")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let weather = forecast_weather(first_events, !no_data.is_empty())?;
    let today = string_field(forecast, "today");
    let until = string_field(forecast, "until");
    let months = forecast.get("months");
    let mut lines = vec![
        format!("Weather: {weather}"),
        format!(
            "Forecast from {today} to {until} ({} month{})",
            js_string(months),
            if number_field(months) == 1.0 { "" } else { "s" }
        ),
    ];

    for bucket in buckets {
        let affecting = number_field(bucket.get("affecting"));
        let total = number_field(bucket.get("total"));
        lines.push(String::new());
        lines.push(string_field(bucket, "label").to_owned());
        lines.push(format!(
            "  {} affecting this repository, {} elsewhere",
            js_number(affecting),
            js_number(total - affecting)
        ));
        if let Some(events) = bucket.get("events").and_then(Value::as_array) {
            for event in events {
                lines.push(format!(
                    "  {}  {} [{}] ({})",
                    string_field(event, "date"),
                    single_line(string_field(event, "title"))?,
                    string_field(event, "severity"),
                    single_line(string_field(event, "ruleId"))?
                ));
                if let Some(findings) = event.get("findings").and_then(Value::as_array) {
                    for finding in findings {
                        lines.push(format!(
                            "    {}",
                            location_text(&source_location_from_value(finding))?
                        ));
                    }
                }
            }
        }
        if let Some(predictions) = bucket.get("predictions").and_then(Value::as_array) {
            for prediction in predictions {
                lines.push(format!("  {}", prediction_text(prediction)?));
            }
        }
    }

    if !no_data.is_empty() {
        lines.push(String::new());
        lines.push("No data".to_owned());
        for entry in no_data {
            let component = string_field(entry, "component");
            let reference = string_field(entry, "reference");
            let reason = string_field(entry, "reason");
            let location = entry
                .get("location")
                .map(source_location_from_value)
                .unwrap_or(SourceLocation {
                    path: String::new(),
                    line: None,
                    column: None,
                    json_pointer: None,
                });
            lines.push(format!(
                "  {} ({}) at {}: {}",
                single_line(component)?,
                single_line(reference)?,
                location_text(&location)?,
                single_line(reason)?
            ));
            lines.push(format!(
                "    Request a rule in Ebb: {}",
                ebb_request_url_parts(component, reference)?
            ));
        }
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn escapes_control_characters_and_builds_request_urls() {
        assert_eq!(
            single_line("a\nb\u{2028}c\u{0000}d").unwrap(),
            "a\\u000ab\\u2028c\\u0000d"
        );
        assert_eq!(
            location_text(&SourceLocation {
                path: "a\nb".into(),
                line: Some(3.0),
                column: None,
                json_pointer: None,
            })
            .unwrap(),
            "a\\u000ab:3"
        );
        let forecast = json!({
            "today": "2026-10-01", "until": "2026-11-01", "months": 1,
            "total": 0, "affecting": 0, "buckets": [], "groups": [],
            "noData": [{
                "component": "pkg:npm/foo", "reference": "1.2.3",
                "reason": "no data", "location": {"path": "package.json", "line": 2}
            }]
        });
        assert_eq!(
            render_forecast_text(&forecast).unwrap(),
            "Weather: cloudy\nForecast from 2026-10-01 to 2026-11-01 (1 month)\n\nNo data\n  pkg:npm/foo (1.2.3) at package.json:2: no data\n    Request a rule in Ebb: https://github.com/velella-sh/ebb/issues/new?template=new-product.yml&title=data%3A+add+foo&purl=pkg%3Anpm%2Ffoo"
        );
    }
}
