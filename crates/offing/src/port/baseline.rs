//! Port of `src/baseline.ts`.

use std::cmp::Ordering;
use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use velella_ebb::registry::is_iso_date;
use velella_ebb::validate::js::locale_compare;

use crate::port::required::{CoreResult, JsError, js_number, js_string, js_trim, required};
use crate::types::{Finding, ScanResult, SuppressionRef, SuppressionState};

const MAX_BASELINE_HISTORY: usize = 100;
const DEFAULT_WARN_DAYS: f64 = 14.0;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

fn parse_iso_day(text: &str) -> Option<NaiveDate> {
    let bytes = text.as_bytes();
    let shaped = bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !shaped {
        return None;
    }
    NaiveDate::from_ymd_opt(
        text[..4].parse().ok()?,
        text[5..7].parse().ok()?,
        text[8..].parse().ok()?,
    )
}

/// Milliseconds for the ISO strings `Date.parse` sees in baselines and history.
fn parse_js_date_ms(text: &str) -> Option<i64> {
    if let Some(day) = parse_iso_day(text) {
        return Some(day.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis());
    }
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|instant| instant.timestamp_millis())
}

fn valid_history_entry(entry: &Value) -> bool {
    let Some(object) = entry.as_object() else {
        return false;
    };
    let Some(at) = object.get("at").and_then(Value::as_str) else {
        return false;
    };
    if parse_js_date_ms(at).is_none() {
        return false;
    }
    object
        .get("count")
        .and_then(Value::as_f64)
        .is_some_and(|count| count.is_finite() && count.fract() == 0.0 && count >= 0.0)
}

fn history_at_ms(entry: &Value) -> Option<i64> {
    entry
        .get("at")
        .and_then(Value::as_str)
        .and_then(parse_js_date_ms)
}

/// ```typescript
/// validHistory(history: unknown): BaselineHistoryEntry[]
/// ```
pub fn valid_history(history: &Value) -> CoreResult<Vec<Value>> {
    let Some(entries) = history.as_array() else {
        return Ok(Vec::new());
    };
    Ok(entries
        .iter()
        .filter(|entry| valid_history_entry(entry))
        .cloned()
        .collect())
}

/// ```typescript
/// appendHistory(history: readonly BaselineHistoryEntry[] | undefined, entry: BaselineHistoryEntry): BaselineHistoryEntry[]
/// ```
pub fn append_history(history: Option<&[Value]>, entry: &Value) -> CoreResult<Vec<Value>> {
    let mut entries: Vec<Value> = history
        .unwrap_or(&[])
        .iter()
        .filter(|item| valid_history_entry(item))
        .cloned()
        .collect();
    entries.push(entry.clone());
    entries.sort_by(
        |left, right| match (history_at_ms(left), history_at_ms(right)) {
            (Some(left_ms), Some(right_ms)) => left_ms.cmp(&right_ms),
            _ => Ordering::Equal,
        },
    );
    if entries.len() > MAX_BASELINE_HISTORY {
        entries = entries.split_off(entries.len() - MAX_BASELINE_HISTORY);
    }
    Ok(entries)
}

/// ```typescript
/// seedHistory(baseline: Baseline): BaselineHistoryEntry[]
/// ```
pub fn seed_history(baseline: &Value) -> CoreResult<Vec<Value>> {
    let Some(created_at) = baseline.get("createdAt").and_then(Value::as_str) else {
        return Ok(Vec::new());
    };
    if parse_js_date_ms(created_at).is_none() {
        return Ok(Vec::new());
    }
    let count = baseline
        .get("findings")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut entry = Map::new();
    entry.insert("at".into(), Value::String(created_at.to_owned()));
    entry.insert("count".into(), json_number(count as f64));
    Ok(vec![Value::Object(entry)])
}

/// ```typescript
/// isHistoryPair(history: readonly BaselineHistoryEntry[]): history is readonly [BaselineHistoryEntry, BaselineHistoryEntry]
/// ```
pub fn is_history_pair(history: &[Value]) -> CoreResult<bool> {
    Ok(history.len() == 2)
}

fn entry_count(entry: &Value) -> f64 {
    entry
        .get("count")
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN)
}

fn entry_at(entry: &Value) -> String {
    js_string(entry.get("at"))
}

/// ```typescript
/// debtTrendLine(history: readonly BaselineHistoryEntry[]): string
/// ```
pub fn debt_trend_line(history: &[Value]) -> CoreResult<String> {
    let last_two = if history.len() <= 2 {
        history
    } else {
        &history[history.len() - 2..]
    };
    if !is_history_pair(last_two)? {
        return Ok("No earlier baseline to compare with.".to_owned());
    }
    let previous = &last_two[0];
    let current = &last_two[1];
    let previous_count = entry_count(previous);
    let current_count = entry_count(current);
    let delta = current_count - previous_count;
    if delta == 0.0 {
        return Ok(format!(
            "Debt is unchanged at {} since {}.",
            js_number(current_count),
            entry_at(previous)
        ));
    }
    Ok(format!(
        "Debt {} by {} ({} to {}) since {}: {}.",
        if delta < 0.0 { "fell" } else { "rose" },
        js_number(delta.abs()),
        js_number(previous_count),
        js_number(current_count),
        entry_at(previous),
        if delta < 0.0 { "better" } else { "worse" }
    ))
}

fn json_field(value: &Value, field: &str) -> Value {
    value.get(field).cloned().unwrap_or(Value::Null)
}

fn usage_path_value(usage: &Value) -> Value {
    usage
        .get("location")
        .and_then(|location| location.get("path"))
        .cloned()
        .unwrap_or(Value::Null)
}

pub trait FingerprintInput {
    fn fingerprint_parts(&self) -> (Value, Value, Value, Vec<Value>);
}

impl FingerprintInput for Finding {
    fn fingerprint_parts(&self) -> (Value, Value, Value, Vec<Value>) {
        let usages = self
            .usages
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|usage| {
                Value::Array(vec![
                    serde_json::to_value(usage.kind).unwrap_or(Value::Null),
                    Value::String(usage.location.path.clone()),
                    Value::String(usage.symbol.clone()),
                ])
            })
            .collect();
        (
            Value::String(self.rule_id.clone()),
            Value::String(self.location.path.clone()),
            Value::String(self.summary.clone()),
            usages,
        )
    }
}

impl FingerprintInput for Value {
    fn fingerprint_parts(&self) -> (Value, Value, Value, Vec<Value>) {
        let usages = self
            .get("usages")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|usage| {
                        Value::Array(vec![
                            json_field(usage, "kind"),
                            usage_path_value(usage),
                            json_field(usage, "symbol"),
                        ])
                    })
                    .collect()
            })
            .unwrap_or_default();
        (
            json_field(self, "ruleId"),
            self.get("location")
                .and_then(|location| location.get("path"))
                .cloned()
                .unwrap_or(Value::Null),
            json_field(self, "summary"),
            usages,
        )
    }
}

/// ```typescript
/// findingFingerprint(finding: Finding): string
/// ```
pub fn finding_fingerprint<F: FingerprintInput + ?Sized>(finding: &F) -> CoreResult<String> {
    let (rule, path, summary, mut usages) = finding.fingerprint_parts();
    usages.sort_by(|left, right| {
        let left_text = serde_json::to_string(left).unwrap_or_default();
        let right_text = serde_json::to_string(right).unwrap_or_default();
        locale_compare(&left_text, &right_text)
    });
    let mut parts = vec![rule, path, summary];
    if !usages.is_empty() {
        parts.push(Value::Array(usages));
    }
    let text = serde_json::to_string(&parts).map_err(|error| JsError::error(error.to_string()))?;
    let digest = Sha256::digest(text.as_bytes());
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// ```typescript
/// suppressionIssues(entry: Suppression): string[]
/// ```
pub fn suppression_issues(entry: &Value) -> CoreResult<Vec<String>> {
    if entry.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'owner')",
        ));
    }
    let mut issues = Vec::new();
    for field in ["owner", "reason"] {
        if let Some(value) = entry.get(field) {
            let valid = match value {
                Value::String(text) => {
                    !js_trim(text).is_empty() && text.encode_utf16().count() <= 500
                }
                _ => false,
            };
            if !valid {
                issues.push(format!(
                    "{field} must be a non-empty string of at most 500 characters"
                ));
            }
        }
    }
    for field in ["created", "expires"] {
        if let Some(value) = entry.get(field)
            && !is_iso_date(value)
        {
            issues.push(format!("{field} must be a valid date (YYYY-MM-DD)"));
        }
    }
    let created = entry.get("created").filter(|value| is_iso_date(value));
    let expires = entry.get("expires").filter(|value| is_iso_date(value));
    if let (Some(created), Some(expires)) = (created, expires)
        && expires.as_str().unwrap_or_default() < created.as_str().unwrap_or_default()
    {
        issues.push("expires must not be before created".to_owned());
    }
    Ok(issues)
}

fn js_object_entries(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let index = |key: &str| {
        key.parse::<u32>()
            .ok()
            .filter(|number| *number != u32::MAX && number.to_string() == key)
    };
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|(key, _)| index(key).map_or((1, 0), |number| (0, number)));
    entries
}

fn json_number(number: f64) -> Value {
    if number.is_finite() && number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_992.0 {
        Value::Number(serde_json::Number::from(number as i64))
    } else {
        serde_json::Number::from_f64(number)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

/// Normalises integral floats to integers, as `JSON.stringify` writes them.
fn js_value(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if number.is_f64()
                && let Some(float) = number.as_f64()
            {
                return json_number(float);
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(js_value).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, js_value(item)))
                .collect(),
        ),
        other => other,
    }
}

/// ```typescript
/// createBaseline(result: ScanResult, suppression: Suppression = {}, previous?: Baseline): Baseline
/// ```
pub fn create_baseline(
    result: &ScanResult,
    suppression: Option<&Value>,
    previous: Option<&Value>,
) -> CoreResult<Value> {
    let empty = Value::Object(Map::new());
    let suppression = suppression.unwrap_or(&empty);
    let issues = suppression_issues(suppression)?;
    if !issues.is_empty() {
        return Err(JsError::error(format!(
            "Invalid suppression: {}.",
            issues.join("; ")
        )));
    }
    let extra: Vec<(String, Value)> = match suppression {
        Value::Object(map) => js_object_entries(map)
            .into_iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        _ => Vec::new(),
    };
    let created_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let mut findings = Vec::with_capacity(result.findings.len());
    for finding in &result.findings {
        let mut entry = Map::new();
        entry.insert(
            "fingerprint".into(),
            Value::String(finding_fingerprint(finding)?),
        );
        entry.insert("ruleId".into(), Value::String(finding.rule_id.clone()));
        entry.insert("path".into(), Value::String(finding.location.path.clone()));
        for (key, value) in &extra {
            entry.insert(key.clone(), value.clone());
        }
        findings.push(Value::Object(entry));
    }
    let mut baseline = Map::new();
    baseline.insert(
        "schemaVersion".into(),
        Value::String("offing.baseline.v1".into()),
    );
    baseline.insert("createdAt".into(), Value::String(created_at.clone()));
    baseline.insert("findings".into(), Value::Array(findings));
    if let Some(previous) = previous.filter(|value| truthy(Some(value))) {
        let history = match previous.get("history") {
            Some(value) if !value.is_null() => valid_history(value)?,
            _ => seed_history(previous)?,
        };
        let mut entry = Map::new();
        entry.insert("at".into(), Value::String(created_at));
        entry.insert("count".into(), json_number(result.findings.len() as f64));
        let history = append_history(Some(&history), &Value::Object(entry))?;
        baseline.insert("history".into(), Value::Array(history));
    }
    Ok(Value::Object(baseline))
}

/// ```typescript
/// writeBaseline(path: string, baseline: Baseline): Promise<void>
/// ```
pub fn write_baseline(path: &str, baseline: &Value) -> CoreResult<()> {
    let text = serde_json::to_string_pretty(&js_value(baseline.clone()))
        .map_err(|error| JsError::error(error.to_string()))?;
    std::fs::write(path, format!("{text}\n")).map_err(|error| JsError::error(error.to_string()))
}

/// ```typescript
/// readBaseline(path: string): Promise<Baseline>
/// ```
pub fn read_baseline(path: &str) -> CoreResult<Value> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_baseline(&text, path)
            .map_err(|error| JsError::new("BaselineInputError", error.message)),
        Err(error) => {
            let message = match error.kind() {
                std::io::ErrorKind::NotFound => {
                    format!("ENOENT: no such file or directory, open '{path}'")
                }
                std::io::ErrorKind::PermissionDenied => {
                    format!("EACCES: permission denied, open '{path}'")
                }
                _ => error.to_string(),
            };
            Err(JsError::new("BaselineInputError", message))
        }
    }
}

/// ```typescript
/// parseBaseline(text: string, path: string): Baseline
/// ```
pub fn parse_baseline(text: &str, path: &str) -> CoreResult<Value> {
    let baseline: Value =
        serde_json::from_str(text).map_err(|error| JsError::syntax_error(error.to_string()))?;
    if baseline.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'schemaVersion')",
        ));
    }
    let schema_ok =
        baseline.get("schemaVersion").and_then(Value::as_str) == Some("offing.baseline.v1");
    let findings = baseline.get("findings").and_then(Value::as_array);
    let Some(findings) = findings.filter(|_| schema_ok) else {
        return Err(JsError::error(format!(
            "Unsupported Offing baseline: {path}"
        )));
    };
    for (index, entry) in findings.iter().enumerate() {
        let issues = suppression_issues(entry)?;
        if !issues.is_empty() {
            return Err(JsError::error(format!(
                "Invalid Offing baseline {path}: findings[{index}]: {}.",
                issues.join("; ")
            )));
        }
    }
    Ok(baseline)
}

/// ```typescript
/// mergeBaselines(baselines: readonly Baseline[]): Baseline
/// ```
pub fn merge_baselines(baselines: &[Value]) -> CoreResult<Value> {
    if baselines.is_empty() {
        return Err(JsError::error("At least one baseline is required."));
    }
    if baselines.len() == 1 {
        return Ok(required(baselines.first(), "the only baseline")?.clone());
    }
    let mut dates: Vec<Value> = Vec::new();
    for baseline in baselines {
        if baseline.is_null() {
            return Err(JsError::type_error(
                "Cannot read properties of null (reading 'createdAt')",
            ));
        }
        if let Some(created) = baseline.get("createdAt") {
            dates.push(created.clone());
        }
    }
    dates.sort_by(|left, right| {
        let left_text = js_string(Some(left));
        let right_text = js_string(Some(right));
        locale_compare(&left_text, &right_text)
    });
    let earliest = required(dates.first().cloned(), "earliest baseline date")?;
    let mut findings = Vec::new();
    for baseline in baselines {
        match baseline.get("findings") {
            Some(Value::Array(items)) => findings.extend(items.iter().cloned()),
            Some(other) => findings.push(other.clone()),
            None => findings.push(Value::Null),
        }
    }
    let mut merged = Map::new();
    merged.insert(
        "schemaVersion".into(),
        Value::String("offing.baseline.v1".into()),
    );
    merged.insert("createdAt".into(), earliest);
    merged.insert("findings".into(), Value::Array(findings));
    Ok(Value::Object(merged))
}

/// ```typescript
/// readBaselines(paths: readonly string[]): Promise<Baseline>
/// ```
pub fn read_baselines(paths: &[String]) -> CoreResult<Value> {
    if paths.is_empty() {
        return Err(JsError::error("At least one baseline path is required."));
    }
    let mut baselines = Vec::with_capacity(paths.len());
    for path in paths {
        baselines.push(read_baseline(path)?);
    }
    merge_baselines(&baselines)
}

/// ```typescript
/// daysBetween(from: string, to: string): number
/// ```
pub fn days_between(from: &str, to: &str) -> CoreResult<f64> {
    let parse = |day: &str| parse_js_date_ms(&format!("{day}T00:00:00Z"));
    match (parse(from), parse(to)) {
        (Some(from_ms), Some(to_ms)) => Ok(((to_ms - from_ms) as f64 / DAY_MS).round()),
        _ => Ok(f64::NAN),
    }
}

fn cmp_f64(left: f64, right: f64) -> Ordering {
    left.partial_cmp(&right).unwrap_or(Ordering::Equal)
}

/// ```typescript
/// expiringSuppressions(matched: readonly BaselineEntry[], today: string, warnWithinDays: number): Array<BaselineEntry & { daysLeft: number }>
/// ```
pub fn expiring_suppressions(
    matched: &[Value],
    today: &str,
    warn_within_days: f64,
) -> CoreResult<Vec<Value>> {
    let mut result = Vec::new();
    for entry in matched {
        let Some(expires) = entry.get("expires").filter(|value| is_iso_date(value)) else {
            continue;
        };
        let Some(expires_text) = expires.as_str() else {
            continue;
        };
        let days_left = days_between(today, expires_text)?;
        if days_left >= 0.0 && days_left <= warn_within_days {
            let mut entry = match entry {
                Value::Object(map) => map.clone(),
                _ => Map::new(),
            };
            entry.insert("daysLeft".into(), json_number(days_left));
            result.push(Value::Object(entry));
        }
    }
    result.sort_by(|left, right| {
        let left_days = left
            .get("daysLeft")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        let right_days = right
            .get("daysLeft")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        cmp_f64(left_days, right_days)
            .then_with(|| locale_compare(&text_field(left, "ruleId"), &text_field(right, "ruleId")))
            .then_with(|| locale_compare(&text_field(left, "path"), &text_field(right, "path")))
    });
    Ok(result)
}

fn text_field(entry: &Value, field: &str) -> String {
    entry
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn truthy_text(entry: &Value, field: &str) -> Option<String> {
    entry
        .get(field)
        .filter(|value| truthy(Some(value)))
        .map(|value| js_string(Some(value)))
}

fn who_parts(entry: &Value) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(owner) = truthy_text(entry, "owner") {
        parts.push(format!("owner: {owner}"));
    }
    if let Some(reason) = truthy_text(entry, "reason") {
        parts.push(format!("reason: {reason}"));
    }
    parts
}

fn parenthetical(parts: &[String]) -> String {
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join("; "))
    }
}

/// ```typescript
/// expiryLine(entry: BaselineEntry & { daysLeft: number }): string
/// ```
pub fn expiry_line(entry: &Value) -> CoreResult<String> {
    let days_left = entry
        .get("daysLeft")
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN);
    let when = if days_left == 0.0 {
        "today".to_owned()
    } else {
        format!(
            "in {} day{}",
            js_number(days_left),
            if days_left == 1.0 { "" } else { "s" }
        )
    };
    let expires = js_string(entry.get("expires"));
    let rule = js_string(entry.get("ruleId"));
    let path = js_string(entry.get("path"));
    let who = parenthetical(&who_parts(entry));
    Ok(format!(
        "Baseline suppression expires {when} ({expires}): {rule} at {path}{who}."
    ))
}

/// ```typescript
/// expiredLine(entry: ExpiredSuppression): string
/// ```
pub fn expired_line(entry: &Value) -> CoreResult<String> {
    let days_ago = entry
        .get("daysAgo")
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN);
    let when = if days_ago == 0.0 {
        "today".to_owned()
    } else {
        format!(
            "{}{} ago",
            js_number(days_ago),
            if days_ago == 1.0 { " day" } else { " days" }
        )
    };
    let expires = js_string(entry.get("expires"));
    let rule = js_string(entry.get("ruleId"));
    let path = js_string(entry.get("path"));
    let who = parenthetical(&who_parts(entry));
    Ok(format!(
        "Baseline suppression expired {when} ({expires}) and no longer hides its finding: {rule} at {path}{who}."
    ))
}

/// ```typescript
/// isExpired(entry: BaselineEntry, today: string | undefined): entry is BaselineEntry & { expires: string }
/// ```
pub fn is_expired(entry: &Value, today: Option<&str>) -> CoreResult<bool> {
    let Some(today) = today else {
        return Ok(false);
    };
    let Some(expires) = entry.get("expires").filter(|value| is_iso_date(value)) else {
        return Ok(false);
    };
    Ok(expires.as_str().unwrap_or_default() < today)
}

/// ```typescript
/// indexByFingerprint(baseline: Baseline): Map<string, BaselineEntry[]>
/// ```
pub fn index_by_fingerprint(baseline: &Value) -> CoreResult<Value> {
    let mut index = Map::new();
    let Some(findings) = baseline.get("findings").and_then(Value::as_array) else {
        return Ok(Value::Object(index));
    };
    for entry in findings {
        let key = js_string(entry.get("fingerprint"));
        match index.get_mut(&key) {
            Some(Value::Array(entries)) => entries.push(entry.clone()),
            _ => {
                index.insert(key, Value::Array(vec![entry.clone()]));
            }
        }
    }
    Ok(Value::Object(index))
}

fn fingerprint_index(baseline: &Value) -> HashMap<String, Vec<Value>> {
    let mut index: HashMap<String, Vec<Value>> = HashMap::new();
    if let Some(findings) = baseline.get("findings").and_then(Value::as_array) {
        for entry in findings {
            let key = js_string(entry.get("fingerprint"));
            index.entry(key).or_default().push(entry.clone());
        }
    }
    index
}

/// ```typescript
/// expiredFrom(entry: BaselineEntry & { expires: string }, today: string | undefined): ExpiredSuppression
/// ```
pub fn expired_from(entry: &Value, today: Option<&str>) -> CoreResult<Value> {
    let today = required(today.map(str::to_owned), "reference day")?;
    let expires = js_string(entry.get("expires"));
    let days_ago = days_between(&expires, &today)?;
    let mut result = Map::new();
    result.insert(
        "ruleId".into(),
        entry.get("ruleId").cloned().unwrap_or(Value::Null),
    );
    result.insert(
        "path".into(),
        entry.get("path").cloned().unwrap_or(Value::Null),
    );
    result.insert("expires".into(), Value::String(expires));
    result.insert("daysAgo".into(), json_number(days_ago));
    if truthy(entry.get("owner")) {
        result.insert(
            "owner".into(),
            entry.get("owner").cloned().unwrap_or(Value::Null),
        );
    }
    if truthy(entry.get("reason")) {
        result.insert(
            "reason".into(),
            entry.get("reason").cloned().unwrap_or(Value::Null),
        );
    }
    Ok(Value::Object(result))
}

/// ```typescript
/// suppressionRef(entry: BaselineEntry & { expires: string }, extra: object): SuppressionRef
/// ```
pub fn suppression_ref(entry: &Value, extra: &Value) -> CoreResult<SuppressionRef> {
    let string_field = |field: &str| {
        entry
            .get(field)
            .map(|value| js_string(Some(value)))
            .unwrap_or_default()
    };
    Ok(SuppressionRef {
        rule_id: string_field("ruleId"),
        path: string_field("path"),
        expires: string_field("expires"),
        owner: truthy_text(entry, "owner"),
        reason: truthy_text(entry, "reason"),
        days_left: extra.get("daysLeft").and_then(Value::as_f64),
        days_ago: extra.get("daysAgo").and_then(Value::as_f64),
    })
}

/// ```typescript
/// sortExpired(expired: readonly ExpiredSuppression[]): ExpiredSuppression[]
/// ```
pub fn sort_expired(expired: &[Value]) -> CoreResult<Vec<Value>> {
    let mut unique: Vec<Value> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for entry in expired {
        let key = format!(
            "{}:{}:{}",
            js_string(entry.get("ruleId")),
            js_string(entry.get("path")),
            js_string(entry.get("expires"))
        );
        if let Some(index) = seen.get(&key) {
            unique[*index] = entry.clone();
        } else {
            seen.insert(key, unique.len());
            unique.push(entry.clone());
        }
    }
    unique.sort_by(|left, right| {
        let left_days = left
            .get("daysAgo")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        let right_days = right
            .get("daysAgo")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        cmp_f64(right_days, left_days)
            .then_with(|| locale_compare(&text_field(left, "ruleId"), &text_field(right, "ruleId")))
            .then_with(|| locale_compare(&text_field(left, "path"), &text_field(right, "path")))
    });
    Ok(unique)
}

fn warn_days(options: &Value) -> f64 {
    options
        .get("warnWithinDays")
        .filter(|value| !value.is_null())
        .and_then(Value::as_f64)
        .unwrap_or(DEFAULT_WARN_DAYS)
}

fn options_today(options: &Value) -> Option<String> {
    options
        .get("today")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// ```typescript
/// suppressionState(hidden: number, expired: readonly ExpiredSuppression[], expiring: ReturnType<typeof expiringSuppressions>, options: ApplyBaselineOptions): SuppressionState
/// ```
pub fn suppression_state(
    hidden: f64,
    expired: &[Value],
    expiring: &Value,
    options: &Value,
) -> CoreResult<SuppressionState> {
    let today = options_today(options);
    let warn = warn_days(options);
    let mut expiring_refs = Vec::new();
    if let Some(entries) = expiring.as_array() {
        for entry in entries {
            let extra = Map::from_iter([(
                "daysLeft".to_owned(),
                entry.get("daysLeft").cloned().unwrap_or(Value::Null),
            )]);
            expiring_refs.push(suppression_ref(entry, &Value::Object(extra))?);
        }
    }
    let expired_refs = expired
        .iter()
        .map(|entry| SuppressionRef {
            rule_id: js_string(entry.get("ruleId")),
            path: js_string(entry.get("path")),
            expires: js_string(entry.get("expires")),
            owner: truthy_text(entry, "owner"),
            reason: truthy_text(entry, "reason"),
            days_left: None,
            days_ago: entry.get("daysAgo").and_then(Value::as_f64),
        })
        .collect();
    Ok(SuppressionState {
        suppressed: hidden,
        today: today.clone(),
        warn_within_days: today.map(|_| warn),
        expiring: expiring_refs,
        expired: expired_refs,
    })
}

fn dedupe_entries(entries: &[Value], key: impl Fn(&Value) -> String) -> Vec<Value> {
    let mut unique: Vec<Value> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for entry in entries {
        let key = key(entry);
        if let Some(index) = seen.get(&key) {
            unique[*index] = entry.clone();
        } else {
            seen.insert(key, unique.len());
            unique.push(entry.clone());
        }
    }
    unique
}

fn evaluate_inner(
    result: &ScanResult,
    baseline: &Value,
    options: Option<&Value>,
) -> CoreResult<(ScanResult, Vec<Value>, Vec<Finding>)> {
    let empty = Value::Object(Map::new());
    let options = options.unwrap_or(&empty);
    let today = options.get("today").and_then(Value::as_str);
    let by_fingerprint = fingerprint_index(baseline);
    let mut matched: Vec<Value> = Vec::new();
    let mut suppressed: Vec<Finding> = Vec::new();
    let mut expired: Vec<Value> = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();
    for finding in &result.findings {
        let fingerprint = finding_fingerprint(finding)?;
        let Some(entries) = by_fingerprint.get(&fingerprint) else {
            findings.push(finding.clone());
            continue;
        };
        let mut live = Vec::new();
        for entry in entries {
            if !is_expired(entry, today)? {
                live.push(entry.clone());
            }
        }
        if live.is_empty() {
            for entry in entries {
                if is_expired(entry, today)? {
                    expired.push(expired_from(entry, today)?);
                }
            }
            findings.push(finding.clone());
        } else {
            matched.extend(live);
            suppressed.push(finding.clone());
        }
    }
    let hidden = (result.findings.len() - findings.len()) as f64;
    let expired_sorted = sort_expired(&expired)?;
    let expiring = match today {
        None => Vec::new(),
        Some(today) => {
            let deduped = dedupe_entries(&matched, |entry| {
                format!(
                    "{}:{}",
                    js_string(entry.get("fingerprint")),
                    js_string(entry.get("expires"))
                )
            });
            expiring_suppressions(&deduped, today, warn_days(options))?
        }
    };
    let mut diagnostics = result.diagnostics.clone();
    diagnostics.push(format!(
        "Suppressed {} finding{} from the baseline.",
        js_number(hidden),
        if hidden == 1.0 { "" } else { "s" }
    ));
    for entry in &expired_sorted {
        diagnostics.push(expired_line(entry)?);
    }
    for entry in &expiring {
        diagnostics.push(expiry_line(entry)?);
    }
    let state = suppression_state(
        hidden,
        &expired_sorted,
        &Value::Array(expiring.clone()),
        options,
    )?;
    let mut evaluated = result.clone();
    evaluated.findings = findings;
    evaluated.diagnostics = diagnostics;
    evaluated.suppressions = Some(state);
    Ok((evaluated, expired_sorted, suppressed))
}

/// ```typescript
/// evaluateBaseline(result: ScanResult, baseline: Baseline, options: ApplyBaselineOptions = {}): { result: ScanResult; expired: ExpiredSuppression[]; suppressed: Finding[] }
/// ```
pub fn evaluate_baseline(
    result: &ScanResult,
    baseline: &Value,
    options: Option<&Value>,
) -> CoreResult<Value> {
    let (evaluated, expired, suppressed) = evaluate_inner(result, baseline, options)?;
    let mut output = Map::new();
    output.insert(
        "result".into(),
        serde_json::to_value(&evaluated).map_err(|error| JsError::error(error.to_string()))?,
    );
    output.insert("expired".into(), Value::Array(expired));
    output.insert(
        "suppressed".into(),
        Value::Array(
            suppressed
                .iter()
                .map(serde_json::to_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| JsError::error(error.to_string()))?,
        ),
    );
    Ok(js_value(Value::Object(output)))
}

/// ```typescript
/// applyBaseline(result: ScanResult, baseline: Baseline, options: ApplyBaselineOptions = {}): ScanResult
/// ```
pub fn apply_baseline(
    result: &ScanResult,
    baseline: &Value,
    options: Option<&Value>,
) -> CoreResult<ScanResult> {
    evaluate_inner(result, baseline, options).map(|(evaluated, _, _)| evaluated)
}

/// ```typescript
/// expiredSuppressionsFail(policy: ExpiredPolicy | undefined, expired: readonly ExpiredSuppression[]): boolean
/// ```
pub fn expired_suppressions_fail(policy: Option<&Value>, expired: &[Value]) -> CoreResult<bool> {
    let is_fail = matches!(policy, Some(Value::String(text)) if text == "fail");
    Ok(is_fail && !expired.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn finding() -> Finding {
        serde_json::from_value(json!({
            "id": "example:file:1",
            "ruleId": "example",
            "detector": "fixture",
            "title": "Example",
            "summary": "A stable finding summary",
            "severity": "high",
            "confidence": "exact",
            "location": { "path": "package.json", "line": 1 },
            "sources": [{ "title": "Source", "url": "https://example.com" }]
        }))
        .unwrap()
    }

    fn result() -> ScanResult {
        serde_json::from_value(json!({
            "schemaVersion": "offing.scan.v1",
            "root": "/fixture",
            "scannedAt": "2026-10-13T00:00:00.000Z",
            "findings": [finding()],
            "diagnostics": []
        }))
        .unwrap()
    }

    fn baseline_with(entries: Vec<Value>) -> Value {
        json!({
            "schemaVersion": "offing.baseline.v1",
            "createdAt": "2026-10-17T00:00:00.000Z",
            "findings": entries
        })
    }

    #[test]
    fn fingerprints_ignore_line_movement_and_include_usages() {
        let base = finding_fingerprint(&finding()).unwrap();
        let mut moved = finding();
        moved.location.line = Some(99.0);
        assert_eq!(base, finding_fingerprint(&moved).unwrap());
        let mut changed = finding();
        changed.summary = "The dependency version changed".into();
        assert_ne!(base, finding_fingerprint(&changed).unwrap());
        assert_eq!(base.len(), 64);
        let mut with_usages = finding();
        with_usages.usages = Some(vec![
            serde_json::from_value(json!({
                "kind": "call",
                "language": "typescript",
                "symbol": "example.run",
                "location": { "path": "src/index.ts", "line": 2, "column": 1 },
                "excerpt": "example.run();"
            }))
            .unwrap(),
        ]);
        assert_ne!(base, finding_fingerprint(&with_usages).unwrap());
        with_usages.usages.as_mut().unwrap()[0].location.line = Some(20.0);
        let mut original = finding();
        original.usages = Some(vec![
            serde_json::from_value(json!({
                "kind": "call",
                "language": "typescript",
                "symbol": "example.run",
                "location": { "path": "src/index.ts", "line": 2, "column": 1 },
                "excerpt": "example.run();"
            }))
            .unwrap(),
        ]);
        assert_eq!(
            finding_fingerprint(&original).unwrap(),
            finding_fingerprint(&with_usages).unwrap()
        );
    }

    #[test]
    fn suppression_issues_match_text_date_and_order_rules() {
        assert_eq!(
            suppression_issues(&json!({})).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            suppression_issues(&json!({
                "owner": "a", "reason": "b", "created": "2026-10-17", "expires": "2026-10-17"
            }))
            .unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            suppression_issues(&json!({"owner": " "})).unwrap(),
            vec!["owner must be a non-empty string of at most 500 characters"]
        );
        assert_eq!(
            suppression_issues(&json!({"expires": "2026-02-30"})).unwrap(),
            vec!["expires must be a valid date (YYYY-MM-DD)"]
        );
        assert_eq!(
            suppression_issues(&json!({"created": "2026-10-17", "expires": "2026-10-16"})).unwrap(),
            vec!["expires must not be before created"]
        );
    }

    #[test]
    fn create_and_apply_baseline_suppress_and_keep_fields_ordered() {
        let baseline = create_baseline(&result(), None, None).unwrap();
        let keys: Vec<&String> = baseline["findings"][0]
            .as_object()
            .unwrap()
            .keys()
            .collect();
        assert_eq!(keys, ["fingerprint", "ruleId", "path"]);
        assert!(baseline.get("history").is_none());
        let filtered = apply_baseline(&result(), &baseline, None).unwrap();
        assert!(filtered.findings.is_empty());
        assert_eq!(
            filtered.diagnostics,
            vec!["Suppressed 1 finding from the baseline."]
        );
        let with_reason = create_baseline(
            &result(),
            Some(&json!({
                "owner": "platform", "reason": "tracked",
                "created": "2026-10-17", "expires": "2027-01-31"
            })),
            None,
        )
        .unwrap();
        let entry = with_reason["findings"][0].as_object().unwrap();
        assert_eq!(
            entry.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "fingerprint",
                "ruleId",
                "path",
                "owner",
                "reason",
                "created",
                "expires"
            ]
        );
        let error =
            create_baseline(&result(), Some(&json!({"expires": "soon"})), None).unwrap_err();
        assert!(
            error
                .message
                .starts_with("Invalid suppression: expires must be a valid date")
        );
    }

    #[test]
    fn parse_and_merge_errors_match() {
        let error = parse_baseline("{}", "base.json").unwrap_err();
        assert_eq!(error.message, "Unsupported Offing baseline: base.json");
        let bad = json!({
            "schemaVersion": "offing.baseline.v1",
            "createdAt": "2026-10-17T00:00:00.000Z",
            "findings": [{ "fingerprint": "a", "ruleId": "r", "path": "p" }, { "expires": "tomorrow" }]
        });
        let error = parse_baseline(&bad.to_string(), "base.json").unwrap_err();
        assert_eq!(
            error.message,
            "Invalid Offing baseline base.json: findings[1]: expires must be a valid date (YYYY-MM-DD)."
        );
        assert_eq!(
            merge_baselines(&[]).unwrap_err().message,
            "At least one baseline is required."
        );
        assert_eq!(
            read_baselines(&[]).unwrap_err().message,
            "At least one baseline path is required."
        );
        let one = baseline_with(vec![]);
        assert_eq!(merge_baselines(std::slice::from_ref(&one)).unwrap(), one);
        let mut other = baseline_with(vec![]);
        other["createdAt"] = json!("2026-01-01T00:00:00.000Z");
        let merged = merge_baselines(&[one, other]).unwrap();
        assert_eq!(merged["createdAt"], "2026-01-01T00:00:00.000Z");
        assert!(merged.get("history").is_none());
        let error = read_baseline("/definitely/missing/offing-baseline.json").unwrap_err();
        assert_eq!(error.name, "BaselineInputError");
    }

    #[test]
    fn history_is_bounded_sorted_and_reports_trend() {
        assert_eq!(
            debt_trend_line(&[]).unwrap(),
            "No earlier baseline to compare with."
        );
        let first = create_baseline(
            &result(),
            None,
            Some(&json!({"schemaVersion": "offing.baseline.v1", "createdAt": "", "findings": []})),
        )
        .unwrap();
        assert_eq!(first["history"].as_array().unwrap().len(), 1);
        assert_eq!(
            debt_trend_line(first["history"].as_array().unwrap()).unwrap(),
            "No earlier baseline to compare with."
        );
        let mut history =
            append_history(None, &json!({"at": "2030-01-01T00:00:00.000Z", "count": 1})).unwrap();
        for day in 0..120 {
            let at = format!("2026-01-{:02}T00:00:00.000Z", (day % 28) + 1);
            history = append_history(Some(&history), &json!({"at": at, "count": day})).unwrap();
        }
        assert_eq!(history.len(), MAX_BASELINE_HISTORY);
        assert_eq!(history.last().unwrap()["at"], "2030-01-01T00:00:00.000Z");
        let cleaned = append_history(
            Some(&[
                json!({"at": "nope", "count": 1}),
                json!({"at": "2026-01-01T00:00:00.000Z", "count": -1}),
            ]),
            &json!({"at": "2026-02-01T00:00:00.000Z", "count": 2}),
        )
        .unwrap();
        assert_eq!(cleaned.len(), 1);
    }

    #[test]
    fn dates_expiring_and_expired_diagnostics() {
        assert_eq!(days_between("2026-10-17", "2026-10-17").unwrap(), 0.0);
        assert_eq!(days_between("2026-10-17", "2026-10-31").unwrap(), 14.0);
        assert_eq!(days_between("2026-12-31", "2027-01-01").unwrap(), 1.0);
        assert_eq!(days_between("2028-02-28", "2028-03-01").unwrap(), 2.0);
        assert_eq!(days_between("2026-10-17", "2026-10-10").unwrap(), -7.0);
        let fp = finding_fingerprint(&finding()).unwrap();
        let entry = |expires: &str| {
            json!({
                "fingerprint": fp, "ruleId": "example", "path": "package.json",
                "expires": expires, "owner": "platform", "reason": "tracked"
            })
        };
        let evaluated = evaluate_baseline(
            &result(),
            &baseline_with(vec![entry("2026-10-10")]),
            Some(&json!({"today": "2026-10-17"})),
        )
        .unwrap();
        assert_eq!(evaluated["result"]["findings"].as_array().unwrap().len(), 1);
        assert_eq!(evaluated["expired"][0]["daysAgo"], 7);
        let diagnostics = evaluated["result"]["diagnostics"].as_array().unwrap();
        assert!(diagnostics.iter().any(|line| line
            == "Baseline suppression expired 7 days ago (2026-10-10) and no longer hides its finding: example at package.json (owner: platform; reason: tracked)."));
        let same_day = evaluate_baseline(
            &result(),
            &baseline_with(vec![entry("2026-10-10")]),
            Some(&json!({"today": "2026-10-10"})),
        )
        .unwrap();
        assert!(
            same_day["result"]["findings"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        let baseline = baseline_with(vec![json!({
            "fingerprint": fp, "ruleId": "example", "path": "package.json",
            "expires": "2026-10-20", "owner": "a", "reason": "r1"
        })]);
        let options = json!({"today": "2026-10-17", "warnWithinDays": 7});
        let soon = evaluate_baseline(&result(), &baseline, Some(&options)).unwrap();
        assert_eq!(
            soon["result"]["suppressions"],
            json!({
                "suppressed": 1, "today": "2026-10-17", "warnWithinDays": 7,
                "expiring": [{"ruleId": "example", "path": "package.json", "expires": "2026-10-20", "owner": "a", "reason": "r1", "daysLeft": 3}],
                "expired": []
            })
        );
        let applied = apply_baseline(&result(), &baseline, Some(&options)).unwrap();
        assert!(applied.diagnostics.iter().any(|line| line
            == "Baseline suppression expires in 3 days (2026-10-20): example at package.json (owner: a; reason: r1)."));
    }

    #[test]
    fn expired_fail_policy_requires_fail_and_nonempty() {
        let expired = vec![json!({"ruleId": "r"})];
        assert!(expired_suppressions_fail(Some(&json!("fail")), &expired).unwrap());
        assert!(!expired_suppressions_fail(Some(&json!("resurface")), &expired).unwrap());
        assert!(!expired_suppressions_fail(None, &expired).unwrap());
        assert!(!expired_suppressions_fail(Some(&json!("fail")), &[]).unwrap());
    }
}
