//! Port of `src/reporters/sarif.ts`.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};
use velella_ebb::validate::js::{number, stringify};

use crate::port::required::{CoreResult, JsError, js_string};
use crate::port::version::VERSION;
use crate::types::{Confidence, Finding, ScanResult, Severity};

const SARIF_SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";

fn js_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn level_for(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low | Severity::Info => "note",
    }
}

fn security_severity(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "9.0",
        Severity::High => "7.0",
        Severity::Medium => "4.0",
        Severity::Low => "1.0",
        Severity::Info => "0.0",
    }
}

fn confidence_text(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::Exact => "exact",
        Confidence::Range => "range",
        Confidence::InferredFromLock => "inferred-from-lock",
    }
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

fn non_empty(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|text| !text.is_empty())
}

/// Help for a rule in code scanning: what to move to, by when, how, and the evidence behind the claim.
pub fn sarif_help(finding: &Finding) -> CoreResult<Value> {
    let mut text = vec![finding.title.clone()];
    let mut markdown = vec![format!("**{}**", finding.title)];
    let mut add = |plain: String, rich: String| {
        text.push(plain);
        markdown.push(rich);
    };
    if let Some(replacement) = non_empty(&finding.replacement) {
        add(
            format!("Replacement: {replacement}"),
            format!("**Replacement:** {replacement}"),
        );
    }
    if let Some(deadline) = non_empty(&finding.deadline) {
        add(
            format!("Deadline: {deadline}"),
            format!("**Deadline:** {deadline}"),
        );
    }
    if let Some(migration) = &finding.migration {
        if !migration.steps.is_empty() {
            let steps: Vec<String> = migration
                .steps
                .iter()
                .enumerate()
                .map(|(index, step)| {
                    format!("{}. {}: {}", index + 1, step.title, step.instructions)
                })
                .collect();
            let mut plain = vec!["Migration:".to_owned()];
            plain.extend(steps.iter().cloned());
            let mut rich = vec!["**Migration**".to_owned(), String::new()];
            rich.extend(steps.iter().cloned());
            add(plain.join("\n"), rich.join("\n"));
        }
        if !migration.verification.is_empty() {
            let mut plain = vec!["Verify:".to_owned()];
            plain.extend(
                migration
                    .verification
                    .iter()
                    .map(|item| format!("- {} ({})", item.command, item.purpose)),
            );
            let mut rich = vec!["**Verify**".to_owned(), String::new()];
            rich.extend(
                migration
                    .verification
                    .iter()
                    .map(|item| format!("- `{}`: {}", item.command, item.purpose)),
            );
            add(plain.join("\n"), rich.join("\n"));
        }
    }
    if !finding.sources.is_empty() {
        let mut plain = vec!["Sources:".to_owned()];
        plain.extend(
            finding
                .sources
                .iter()
                .map(|source| format!("- {}: {}", source.title, source.url)),
        );
        let mut rich = vec!["**Sources**".to_owned(), String::new()];
        rich.extend(
            finding
                .sources
                .iter()
                .map(|source| format!("- [{}]({})", source.title, source.url)),
        );
        add(plain.join("\n"), rich.join("\n"));
    }
    let mut help = Map::new();
    help.insert("text".into(), Value::String(text.join("\n\n")));
    help.insert("markdown".into(), Value::String(markdown.join("\n\n")));
    Ok(Value::Object(help))
}

/// ```typescript
/// lifecycleProperties(finding: Finding)
/// ```
pub fn lifecycle_properties(finding: &Finding) -> CoreResult<Value> {
    let mut properties = Map::new();
    properties.insert(
        "severity".into(),
        Value::String(finding.severity.as_str().to_owned()),
    );
    if let Some(deadline) = non_empty(&finding.deadline) {
        properties.insert("endOfLifeDate".into(), Value::String(deadline.to_owned()));
    }
    if let Some(source) = finding.sources.first() {
        properties.insert("source".into(), Value::String(source.url.clone()));
    }
    if let Some(replacement) = non_empty(&finding.replacement) {
        properties.insert("replacement".into(), Value::String(replacement.to_owned()));
    }
    Ok(Value::Object(properties))
}

/// One SARIF rule descriptor per rule id, taken from its first finding.
pub fn sarif_rules(findings: &[Finding], rule_ids: &[String]) -> CoreResult<Value> {
    let mut rules = Vec::new();
    for rule_id in rule_ids {
        let Some(finding) = findings.iter().find(|finding| &finding.rule_id == rule_id) else {
            continue;
        };
        let mut rule = Map::new();
        rule.insert("id".into(), Value::String(rule_id.clone()));
        rule.insert("name".into(), Value::String(rule_id.clone()));
        rule.insert(
            "shortDescription".into(),
            Value::Object(Map::from_iter([(
                "text".into(),
                Value::String(finding.title.clone()),
            )])),
        );
        rule.insert("help".into(), sarif_help(finding)?);
        if let Some(source) = finding.sources.first() {
            rule.insert("helpUri".into(), Value::String(source.url.clone()));
        }
        rule.insert(
            "defaultConfiguration".into(),
            Value::Object(Map::from_iter([(
                "level".into(),
                Value::String(level_for(finding.severity).to_owned()),
            )])),
        );
        let lifecycle = lifecycle_properties(finding)?;
        let mut properties = Map::new();
        properties.insert(
            "tags".into(),
            Value::Array(vec![
                Value::String("lifecycle".into()),
                Value::String(finding.detector.clone()),
            ]),
        );
        properties.insert(
            "security-severity".into(),
            Value::String(security_severity(finding.severity).to_owned()),
        );
        properties.insert("offingLifecycle".into(), lifecycle);
        rule.insert("properties".into(), Value::Object(properties));
        rules.push(Value::Object(rule));
    }
    Ok(Value::Array(rules))
}

/// One SARIF result for a finding.
pub fn sarif_result(
    finding: &Finding,
    rule_ids: &[String],
    justification: Option<&str>,
) -> CoreResult<Value> {
    let mut result = Map::new();
    result.insert("ruleId".into(), Value::String(finding.rule_id.clone()));
    let rule_index = rule_ids
        .iter()
        .position(|id| id == &finding.rule_id)
        .map_or(-1i64, |index| index as i64);
    result.insert("ruleIndex".into(), Value::from(rule_index));
    result.insert(
        "level".into(),
        Value::String(level_for(finding.severity).to_owned()),
    );
    result.insert(
        "message".into(),
        Value::Object(Map::from_iter([(
            "text".into(),
            Value::String(finding.summary.clone()),
        )])),
    );

    let mut location = Map::new();
    if let Some(pointer) = finding
        .location
        .json_pointer
        .as_deref()
        .filter(|pointer| !pointer.is_empty())
    {
        location.insert(
            "logicalLocations".into(),
            Value::Array(vec![Value::Object(Map::from_iter([(
                "fullyQualifiedName".into(),
                Value::String(pointer.to_owned()),
            )]))]),
        );
    }
    let mut physical = Map::new();
    let mut artifact = Map::new();
    artifact.insert("uri".into(), Value::String(finding.location.path.clone()));
    artifact.insert("uriBaseId".into(), Value::String("%SRCROOT%".into()));
    physical.insert("artifactLocation".into(), Value::Object(artifact));
    if let Some(line) = finding
        .location
        .line
        .filter(|line| *line != 0.0 && !line.is_nan())
    {
        physical.insert(
            "region".into(),
            Value::Object(Map::from_iter([("startLine".into(), number(line))])),
        );
    }
    location.insert("physicalLocation".into(), Value::Object(physical));
    result.insert(
        "locations".into(),
        Value::Array(vec![Value::Object(location)]),
    );
    result.insert(
        "partialFingerprints".into(),
        Value::Object(Map::from_iter([(
            "offingFindingId/v1".into(),
            Value::String(finding.id.clone()),
        )])),
    );
    if let Some(justification) = justification.filter(|text| !text.is_empty()) {
        result.insert(
            "suppressions".into(),
            Value::Array(vec![Value::Object(Map::from_iter([
                ("kind".into(), Value::String("external".into())),
                ("status".into(), Value::String("accepted".into())),
                (
                    "justification".into(),
                    Value::String(justification.to_owned()),
                ),
            ]))]),
        );
    }

    let mut properties = Map::new();
    properties.insert(
        "confidence".into(),
        Value::String(confidence_text(finding.confidence).to_owned()),
    );
    properties.insert(
        "security-severity".into(),
        Value::String(security_severity(finding.severity).to_owned()),
    );
    properties.insert("offingLifecycle".into(), lifecycle_properties(finding)?);
    if let Some(effort) = &finding.effort {
        let value =
            serde_json::to_value(effort).map_err(|error| JsError::error(error.to_string()))?;
        properties.insert("offingEffort".into(), normalize_numbers(value));
    }
    if let Some(affected_packages) = finding.affected_packages {
        properties.insert(
            "offingPackages".into(),
            Value::Array(
                finding
                    .packages
                    .clone()
                    .unwrap_or_default()
                    .into_iter()
                    .map(Value::String)
                    .collect(),
            ),
        );
        properties.insert("offingAffectedPackages".into(), number(affected_packages));
    }
    result.insert("properties".into(), Value::Object(properties));
    Ok(Value::Object(result))
}

/// Include only fixed data facts and labeled advisory evidence in the run property bag.
pub fn report_properties(result: &ScanResult, options: Option<&Value>) -> CoreResult<Value> {
    let mut properties = Map::new();
    if let Some(data) = &result.data {
        let mut offing_data = Map::new();
        offing_data.insert(
            "source".into(),
            Value::String(data.source.as_str().to_owned()),
        );
        offing_data.insert("version".into(), Value::String(data.version.clone()));
        offing_data.insert(
            "reviewedThrough".into(),
            Value::String(data.reviewed_through.clone()),
        );
        properties.insert("offingData".into(), Value::Object(offing_data));
    }
    let predictions = options
        .and_then(|value| value.get("predictions"))
        .and_then(Value::as_array);
    if let Some(predictions) = predictions.filter(|list| !list.is_empty()) {
        properties.insert(
            "offingPredictedEol".into(),
            Value::Array(predictions.clone()),
        );
    }
    Ok(Value::Object(properties))
}

fn parse_finding(value: &Value) -> CoreResult<Finding> {
    let mut map = value.as_object().cloned().unwrap_or_default();
    let ensure = |map: &mut Map<String, Value>, key: &str, fallback: Value| {
        if !map.contains_key(key) {
            map.insert(key.to_owned(), fallback);
        }
    };
    ensure(&mut map, "id", Value::String(String::new()));
    ensure(&mut map, "ruleId", Value::String(String::new()));
    ensure(&mut map, "detector", Value::String(String::new()));
    ensure(&mut map, "title", Value::String(String::new()));
    ensure(&mut map, "summary", Value::String(String::new()));
    ensure(&mut map, "severity", Value::String("info".into()));
    ensure(&mut map, "confidence", Value::String("exact".into()));
    ensure(
        &mut map,
        "location",
        Value::Object(Map::from_iter([(
            "path".into(),
            Value::String(String::new()),
        )])),
    );
    if let Some(Value::Object(location)) = map.get_mut("location")
        && !location.contains_key("path")
    {
        location.insert("path".into(), Value::String(String::new()));
    }
    ensure(&mut map, "sources", Value::Array(Vec::new()));
    serde_json::from_value(Value::Object(map))
        .map_err(|error| JsError::type_error(error.to_string()))
}

fn finding_order(left: &Finding, right: &Finding) -> Ordering {
    let line_order = (left.location.line.unwrap_or(0.0))
        .partial_cmp(&right.location.line.unwrap_or(0.0))
        .unwrap_or(Ordering::Equal);
    js_cmp(&left.location.path, &right.location.path)
        .then(line_order)
        .then_with(|| js_cmp(&left.rule_id, &right.rule_id))
        .then_with(|| js_cmp(&left.id, &right.id))
}

/// ```typescript
/// renderSarif(result: ScanResult, options?: ReporterOptions): string
/// ```
pub fn render_sarif(result: &ScanResult, options: Option<&Value>) -> CoreResult<String> {
    let suppressions = options.and_then(|value| value.get("sarifSuppressions"));
    let baseline_values: &[Value] = suppressions
        .and_then(|value| value.get("baseline"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let policy_values: &[Value] = suppressions
        .and_then(|value| value.get("policy"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let mut justifications: HashMap<String, String> = HashMap::new();
    for finding in policy_values {
        if let Some(id) = finding.get("id").and_then(Value::as_str) {
            justifications.insert(id.to_owned(), "Offing policy exception".into());
        }
    }
    for finding in baseline_values {
        if let Some(id) = finding.get("id").and_then(Value::as_str) {
            justifications.insert(id.to_owned(), "Offing baseline".into());
        }
    }

    let mut baseline_findings = Vec::with_capacity(baseline_values.len());
    for finding in baseline_values {
        baseline_findings.push(parse_finding(finding)?);
    }
    let mut findings = result.findings.clone();
    findings.extend(baseline_findings);
    findings.sort_by(finding_order);

    let mut seen_rules = HashSet::new();
    let mut rule_ids: Vec<String> = Vec::new();
    for finding in &findings {
        if seen_rules.insert(finding.rule_id.clone()) {
            rule_ids.push(finding.rule_id.clone());
        }
    }
    rule_ids.sort_by(|left, right| js_cmp(left, right));
    let rules = sarif_rules(&findings, &rule_ids)?;

    let category = match options.and_then(|value| value.get("sarifCategory")) {
        None | Some(Value::Null) => "offing".to_owned(),
        Some(value) => js_string(Some(value)),
    };
    let mut properties = Map::new();
    properties.insert(
        "offingSarifProfile".into(),
        Value::String("offing.sarif.v1".into()),
    );
    if let Value::Object(report) = report_properties(result, options)? {
        for (key, value) in report {
            properties.insert(key, value);
        }
    }
    let mut results = Vec::with_capacity(findings.len());
    for finding in &findings {
        let justification = justifications.get(&finding.id).map(String::as_str);
        results.push(sarif_result(finding, &rule_ids, justification)?);
    }
    let mut driver = Map::new();
    driver.insert("name".into(), Value::String("Offing".into()));
    driver.insert("version".into(), Value::String(VERSION.to_owned()));
    driver.insert(
        "informationUri".into(),
        Value::String("https://github.com/velella-sh/offing".into()),
    );
    driver.insert("rules".into(), rules);
    let run = Value::Object(Map::from_iter([
        (
            "tool".into(),
            Value::Object(Map::from_iter([("driver".into(), Value::Object(driver))])),
        ),
        (
            "automationDetails".into(),
            Value::Object(Map::from_iter([(
                "id".into(),
                Value::String(format!("{category}/")),
            )])),
        ),
        ("properties".into(), Value::Object(properties)),
        ("results".into(), Value::Array(results)),
    ]));
    let sarif = Value::Object(Map::from_iter([
        ("$schema".into(), Value::String(SARIF_SCHEMA.into())),
        ("version".into(), Value::String("2.1.0".into())),
        ("runs".into(), Value::Array(vec![run])),
    ]));
    Ok(stringify(&sarif, 2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn renders_the_sample_sarif_shape() {
        let result: ScanResult = serde_json::from_value(json!({
            "schemaVersion": "offing.scan.v1",
            "root": "/repo",
            "scannedAt": "2026-10-16T00:00:00.000Z",
            "diagnostics": [],
            "data": {"source": "bundled", "version": "0.3.4", "createdAt": null, "reviewedThrough": "2026-10-16", "ageDays": 0, "stale": false},
            "findings": [{
                "id": "npm.x:package.json:1", "ruleId": "npm.x", "detector": "npm",
                "title": "X", "summary": "X summary", "severity": "high", "confidence": "exact",
                "location": {"path": "package.json", "line": 1}, "replacement": "Y",
                "deadline": "2026-12-01", "sources": [{"title": "Source", "url": "https://example.com"}]
            }]
        }))
        .unwrap();
        let rendered = render_sarif(
            &result,
            Some(&json!({"sarifCategory": "test", "predictions": []})),
        )
        .unwrap();
        assert!(
            rendered.starts_with(
                "{\n  \"$schema\": \"https://json.schemastore.org/sarif-2.1.0.json\",\n"
            )
        );
        assert!(rendered.contains("\"offingData\": {\n          \"source\": \"bundled\""));
        assert!(rendered.contains("\"security-severity\": \"7.0\""));
        assert!(!rendered.contains("offingPredictedEol"));
    }
}
