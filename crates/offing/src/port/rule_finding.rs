//! Port of `src/rule-finding.ts`.

use crate::port::required::{CoreResult, JsError};
use crate::types::{
    DetectorFinding, DetectorFindingSupport, Effort, EvidenceSource, MigrationGuidance,
    ReplacementRequirements, Severity, SourceLocation, SourceUsage,
};
use serde_json::Value;

fn string_field(rule: &Value, key: &str) -> CoreResult<String> {
    rule.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| JsError::type_error(format!("rule field `{key}` must be a string")))
}

fn optional_string(rule: &Value, key: &str) -> Option<String> {
    rule.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// The finding a reviewed rule produces at one declaration.
pub fn rule_finding(
    rule: &Value,
    path: &str,
    line: f64,
    summary: &str,
) -> CoreResult<DetectorFinding> {
    let id = string_field(rule, "id")?;
    let title = string_field(rule, "title")?;
    let severity_value = rule
        .get("severity")
        .cloned()
        .ok_or_else(|| JsError::type_error("rule field `severity` is required"))?;
    let severity: Severity = serde_json::from_value(severity_value)
        .map_err(|error| JsError::type_error(error.to_string()))?;
    let sources_value = rule
        .get("sources")
        .cloned()
        .unwrap_or_else(|| Value::Array(vec![]));
    let sources: Vec<EvidenceSource> = serde_json::from_value(sources_value)
        .map_err(|error| JsError::type_error(error.to_string()))?;
    let requires = match rule.get("requires") {
        Some(value) if !value.is_null() => Some(
            serde_json::from_value::<ReplacementRequirements>(value.clone())
                .map_err(|error| JsError::type_error(error.to_string()))?,
        ),
        _ => None,
    };
    let migration = match rule.get("migration") {
        Some(value) if !value.is_null() => Some(
            serde_json::from_value::<MigrationGuidance>(value.clone())
                .map_err(|error| JsError::type_error(error.to_string()))?,
        ),
        _ => None,
    };
    let _ = (
        std::any::type_name::<SourceLocation>(),
        std::any::type_name::<DetectorFindingSupport>(),
        std::any::type_name::<SourceUsage>(),
        std::any::type_name::<Effort>(),
    );
    Ok(DetectorFinding {
        id: format!("{id}:{path}:{}", js_number_text(line)),
        rule_id: id,
        title,
        summary: summary.to_owned(),
        severity,
        confidence: None,
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(line),
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: optional_string(rule, "replacement"),
        requires,
        deadline: optional_string(rule, "deadline"),
        support: None,
        sources,
        advisory_ids: None,
        usages: None,
        impact: None,
        migration,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

fn js_number_text(number: f64) -> String {
    if number.fract() == 0.0 {
        format!("{}", number as i64)
    } else {
        format!("{number}")
    }
}

/// Orders by path, then line.
pub fn compare_by_location(left: &Value, right: &Value) -> CoreResult<f64> {
    let left_path = left
        .pointer("/location/path")
        .and_then(Value::as_str)
        .unwrap_or("");
    let right_path = right
        .pointer("/location/path")
        .and_then(Value::as_str)
        .unwrap_or("");
    if left_path != right_path {
        return Ok(if left_path < right_path { -1.0 } else { 1.0 });
    }
    let left_line = left
        .pointer("/location/line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let right_line = right
        .pointer("/location/line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    Ok(left_line - right_line)
}

/// Sorts findings by location, then id.
pub fn sort_findings(findings: &mut [DetectorFinding]) -> CoreResult<()> {
    findings.sort_by(|left, right| {
        left.location
            .path
            .cmp(&right.location.path)
            .then_with(|| {
                left.location
                    .line
                    .unwrap_or(0.0)
                    .partial_cmp(&right.location.line.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| js_cmp(&left.id, &right.id))
    });
    Ok(())
}

fn js_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    left.cmp(right)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_the_reviewed_finding() {
        let rule = json!({
            "id": "npm.package.foo",
            "title": "Foo",
            "severity": "high",
            "sources": [{"title": "Source", "url": "https://example.com"}],
            "replacement": "bar"
        });
        let finding = rule_finding(&rule, "package.json", 12.0, "summary").unwrap();
        assert_eq!(finding.id, "npm.package.foo:package.json:12");
        assert_eq!(finding.location.line, Some(12.0));
        assert_eq!(finding.replacement.as_deref(), Some("bar"));
    }
}
