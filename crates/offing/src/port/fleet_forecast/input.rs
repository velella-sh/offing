//! Port of `src/fleet-forecast/input.ts`.

use serde_json::{Map, Value};

use crate::port::fleet_forecast::model::repository_key;
use crate::port::required::{CoreResult, JsError};

const RECORDING_ERROR: &str = "Expected an offing.fleet.v1 recording with forecast evidence. Create one with offing fleet <org> --json --forecast-input.";

fn input_error(message: &str) -> JsError {
    JsError::error(message)
}

fn is_name(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    let length = text.encode_utf16().count();
    if length == 0 || length > 4096 || text.chars().any(char::is_control) {
        return None;
    }
    Some(text.to_owned())
}

fn is_day(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    velella_ebb::registry::is_iso_date(value).then(|| text.to_owned())
}

fn owners(value: &Value) -> Option<Vec<String>> {
    let items = value.as_array()?;
    let mut values = Vec::with_capacity(items.len());
    for item in items {
        values.push(is_name(item)?);
    }
    values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    values.dedup();
    Some(values)
}

fn location(value: &Value) -> Option<Value> {
    let object = value.as_object()?;
    let path = object.get("path").and_then(is_name)?;
    if path.starts_with('/')
        || path.starts_with('\\')
        || (path.as_bytes().get(1) == Some(&b':') && path.as_bytes()[0].is_ascii_alphabetic())
        || path.contains('\\')
        || path
            .split('/')
            .any(|segment| segment == "." || segment == "..")
    {
        return None;
    }
    let mut output = Map::new();
    output.insert("path".into(), Value::String(path));
    for key in ["line", "column"] {
        if let Some(value) = object.get(key) {
            let number = value.as_f64()?;
            if !number.is_finite()
                || number.fract() != 0.0
                || number < 1.0
                || number > 9_007_199_254_740_991.0
            {
                return None;
            }
            output.insert(key.into(), Value::from(number as i64));
        }
    }
    if let Some(value) = object.get("jsonPointer") {
        let text = value.as_str()?;
        output.insert("jsonPointer".into(), Value::String(text.to_owned()));
    }
    Some(Value::Object(output))
}

fn observation(value: &Value) -> Option<Value> {
    let object = value.as_object()?;
    let rule_id = is_name(object.get("ruleId")?)?;
    let location = location(object.get("location")?)?;
    let deadline = if object.get("deadline")?.is_null() {
        Value::Null
    } else {
        Value::String(is_day(object.get("deadline")?)?)
    };
    let owners = owners(object.get("owners")?)?;
    Some(serde_json::json!({
        "ruleId": rule_id,
        "location": location,
        "deadline": deadline,
        "owners": owners,
    }))
}

fn evidence(value: &Value) -> Option<Value> {
    let object = value.as_object()?;
    let mut findings = Vec::new();
    for item in object.get("findings")?.as_array()? {
        findings.push(observation(item)?);
    }
    let mut no_data = Vec::new();
    for item in object.get("noData")?.as_array()? {
        no_data.push(Value::Array(
            owners(item)?.into_iter().map(Value::String).collect(),
        ));
    }
    Some(serde_json::json!({
        "findings": findings,
        "noData": no_data,
    }))
}

type RepositoryStatusParts = (Value, Option<Value>, Option<String>, Option<Value>);

fn clean_repository_status(value: &Value) -> Option<RepositoryStatusParts> {
    let object = value.as_object()?;
    let name = is_name(object.get("name")?)?;
    let host = is_name(object.get("host")?)?;
    let commit = match object.get("commit")? {
        Value::Null => None,
        Value::String(text) => {
            let bytes = text.as_bytes();
            if (bytes.len() == 40 || bytes.len() == 64)
                && bytes
                    .iter()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
            {
                Some(text.clone())
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let status = match object.get("status")?.as_str()? {
        "scanned" | "cached" | "skipped" | "failed" => object.get("status")?.as_str()?.to_owned(),
        _ => return None,
    };
    let evidence = match object.get("forecastEvidence") {
        None => None,
        Some(value) => Some(evidence(value)?),
    };
    Some((
        Value::Object(Map::from_iter([
            ("name".into(), Value::String(name)),
            ("host".into(), Value::String(host)),
            (
                "commit".into(),
                commit.clone().map(Value::String).unwrap_or(Value::Null),
            ),
            ("status".into(), Value::String(status)),
        ])),
        evidence,
        commit,
        None,
    ))
}

pub fn parse_forecast_recording(source: &Value) -> CoreResult<Value> {
    let invalid = || input_error(RECORDING_ERROR);
    let object = source.as_object().ok_or_else(invalid)?;
    if object.get("schemaVersion").and_then(Value::as_str) != Some("offing.fleet.v1") {
        return Err(invalid());
    }
    let today = is_day(object.get("forecastAsOf").ok_or_else(invalid)?).ok_or_else(invalid)?;
    let statuses = object
        .get("repositoryStatus")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?;
    let mut seen = std::collections::HashSet::new();
    let mut repositories = Vec::new();
    for row in statuses {
        let (clean, forecast_evidence, commit, _) =
            clean_repository_status(row).ok_or_else(invalid)?;
        let host = clean.get("host").and_then(Value::as_str).unwrap_or("");
        let repository = clean.get("name").and_then(Value::as_str).unwrap_or("");
        let key = repository_key(host, repository);
        if !seen.insert(key) {
            return Err(input_error(
                "Duplicate repository in the fleet forecast recording.",
            ));
        }
        let status = clean.get("status").and_then(Value::as_str).unwrap_or("");
        let complete = status == "scanned" || status == "cached";
        if complete != forecast_evidence.is_some() || (complete && commit.is_none()) {
            return Err(input_error(
                "Missing or inconsistent pinned evidence in the fleet forecast recording.",
            ));
        }
        let mut entry = Map::new();
        entry.insert("host".into(), Value::String(host.to_owned()));
        entry.insert("repository".into(), Value::String(repository.to_owned()));
        if let Some(evidence) = forecast_evidence {
            entry.insert("evidence".into(), evidence);
        }
        repositories.push(Value::Object(entry));
    }
    Ok(serde_json::json!({
        "today": today,
        "repositories": repositories,
    }))
}

pub fn read_forecast_json(file: &str) -> CoreResult<Value> {
    let bytes = std::fs::read(file).map_err(|_| {
        input_error(&format!(
            "Cannot read forecast JSON from {}.",
            serde_json::to_string(file).unwrap_or_default()
        ))
    })?;
    let text = String::from_utf8_lossy(&bytes);
    velella_ebb::validate::js::parse(&text).map_err(|_| {
        input_error(&format!(
            "Cannot read forecast JSON from {}.",
            serde_json::to_string(file).unwrap_or_default()
        ))
    })
}

fn natural(value: &Value) -> Option<f64> {
    let number = value.as_f64()?;
    (number.is_finite()
        && number.fract() == 0.0
        && (0.0..=9_007_199_254_740_991.0).contains(&number))
    .then_some(number)
}

fn previous_group(value: &Value, with_host: bool) -> Option<Value> {
    let object = value.as_object()?;
    let name = is_name(object.get("name")?)?;
    let coverage = object.get("coverage")?.as_object()?;
    let classified = natural(coverage.get("classified")?)?;
    let no_data = natural(coverage.get("noData")?)?;
    let share = match coverage.get("share")? {
        Value::Null => Value::Null,
        Value::Number(number) => {
            let value = number.as_f64()?;
            if !(0.0..=1.0).contains(&value) {
                return None;
            }
            velella_ebb::validate::js::number(value)
        }
        _ => return None,
    };
    let buckets = object.get("buckets")?.as_array()?;
    if buckets.len() != 3 {
        return None;
    }
    let mut clean_buckets = Vec::new();
    for bucket in buckets {
        let entry = bucket.as_object()?;
        let months = entry.get("months")?.as_f64()?;
        if !matches!(months, 3.0 | 6.0 | 12.0) {
            return None;
        }
        let months = months as u64;
        let until = is_day(entry.get("until")?)?;
        let mut items = Vec::new();
        for item in entry.get("items")?.as_array()? {
            let item_object = item.as_object()?;
            let host = is_name(item_object.get("host")?)?;
            let repository = is_name(item_object.get("repository")?)?;
            let rule_id = is_name(item_object.get("ruleId")?)?;
            let location = location(item_object.get("location")?)?;
            let deadline = is_day(item_object.get("deadline")?)?;
            let owners_value = item_object.get("owners")?.as_array()?;
            if owners_value.is_empty() {
                return None;
            }
            let owners_json: Vec<Value> = owners_value
                .iter()
                .map(|owner| is_name(owner).map(Value::String))
                .collect::<Option<Vec<_>>>()?;
            let mut clean = Map::new();
            clean.insert("ruleId".into(), Value::String(rule_id));
            clean.insert("location".into(), location);
            clean.insert("deadline".into(), Value::String(deadline));
            clean.insert("owners".into(), Value::Array(owners_json));
            clean.insert("host".into(), Value::String(host));
            clean.insert("repository".into(), Value::String(repository));
            items.push(Value::Object(clean));
        }
        clean_buckets.push(serde_json::json!({
            "months": months,
            "until": until,
            "items": items,
        }));
    }
    let mut output = Map::new();
    output.insert("name".into(), Value::String(name));
    output.insert(
        "coverage".into(),
        serde_json::json!({
            "classified": velella_ebb::validate::js::number(classified),
            "noData": velella_ebb::validate::js::number(no_data),
            "share": share,
        }),
    );
    output.insert("buckets".into(), Value::Array(clean_buckets));
    if with_host {
        let host = is_name(object.get("host")?)?;
        output.insert("host".into(), Value::String(host));
    }
    Some(Value::Object(output))
}

/// ```typescript
/// readPreviousForecast(file: string): Promise<FleetForecast>
/// ```
pub fn read_previous_forecast(file: &str) -> CoreResult<Value> {
    let source = read_forecast_json(file)?;
    let invalid = || input_error("The previous file must be an offing.fleet-forecast.v1 report.");
    let object = source.as_object().ok_or_else(invalid)?;
    if object.get("schemaVersion").and_then(Value::as_str) != Some("offing.fleet-forecast.v1") {
        return Err(invalid());
    }
    let today = is_day(object.get("today").ok_or_else(invalid)?).ok_or_else(invalid)?;
    let repository_count =
        natural(object.get("repositoryCount").ok_or_else(invalid)?).ok_or_else(invalid)?;
    let mut unavailable = Vec::new();
    for item in object
        .get("unavailable")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?
    {
        let entry = item.as_object().ok_or_else(invalid)?;
        let host = is_name(entry.get("host").ok_or_else(invalid)?).ok_or_else(invalid)?;
        let repository =
            is_name(entry.get("repository").ok_or_else(invalid)?).ok_or_else(invalid)?;
        unavailable.push(serde_json::json!({"host": host, "repository": repository}));
    }
    let coverage = object.get("coverage").ok_or_else(invalid)?;
    let coverage_object = coverage.as_object().ok_or_else(invalid)?;
    let classified =
        natural(coverage_object.get("classified").ok_or_else(invalid)?).ok_or_else(invalid)?;
    let no_data =
        natural(coverage_object.get("noData").ok_or_else(invalid)?).ok_or_else(invalid)?;
    let share = match coverage_object.get("share").ok_or_else(invalid)? {
        Value::Null => Value::Null,
        value => {
            let number = value.as_f64().ok_or_else(invalid)?;
            if !(0.0..=1.0).contains(&number) {
                return Err(invalid());
            }
            velella_ebb::validate::js::number(number)
        }
    };
    let coverage = serde_json::json!({
        "classified": velella_ebb::validate::js::number(classified),
        "noData": velella_ebb::validate::js::number(no_data),
        "share": share,
    });
    let mut by_owner = Vec::new();
    for group in object
        .get("byOwner")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?
    {
        by_owner.push(previous_group(group, false).ok_or_else(invalid)?);
    }
    let mut by_repository = Vec::new();
    for group in object
        .get("byRepository")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?
    {
        by_repository.push(previous_group(group, true).ok_or_else(invalid)?);
    }
    Ok(serde_json::json!({
        "schemaVersion": "offing.fleet-forecast.v1",
        "today": today,
        "repositoryCount": velella_ebb::validate::js::number(repository_count),
        "unavailable": unavailable,
        "coverage": coverage,
        "byOwner": by_owner,
        "byRepository": by_repository,
    }))
}
