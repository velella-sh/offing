//! Port of `src/rule-finding.ts`.

use crate::port::collation::locale_compare;
use crate::port::required::{CoreResult, JsError};
use crate::types::{
    DetectorFinding, DetectorFindingSupport, Effort, EvidenceSource, MigrationGuidance, Severity,
    SourceLocation, SourceUsage,
};
use serde_json::Value;

fn string_field(rule: &Value, key: &str) -> CoreResult<String> {
    rule.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| JsError::type_error(format!("rule field `{key}` must be a string")))
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|value| value != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn optional_string(rule: &Value, key: &str) -> Option<String> {
    rule.get(key)
        .filter(|value| js_truthy(value))
        .and_then(Value::as_str)
        .map(str::to_owned)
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
    let migration = match rule.get("migration").filter(|value| js_truthy(value)) {
        Some(value) => Some(
            serde_json::from_value::<MigrationGuidance>(value.clone())
                .map_err(|error| JsError::type_error(error.to_string()))?,
        ),
        None => None,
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
        requires: None,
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
        let ordering = left_path.encode_utf16().cmp(right_path.encode_utf16());
        return Ok(if ordering.is_lt() { -1.0 } else { 1.0 });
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
            .encode_utf16()
            .cmp(right.location.path.encode_utf16())
            .then_with(|| {
                left.location
                    .line
                    .unwrap_or(0.0)
                    .partial_cmp(&right.location.line.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| locale_compare(&left.id, &right.id))
    });
    Ok(())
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

    #[test]
    fn omits_requires_and_empty_optional_fields() {
        let rule = json!({
            "id": "npm.package.foo",
            "title": "Foo",
            "severity": "high",
            "sources": [],
            "replacement": "",
            "deadline": "",
            "requires": {"node": "18.0.0"}
        });
        let finding = rule_finding(&rule, "package.json", 1.0, "summary").unwrap();
        assert_eq!(finding.requires, None);
        assert_eq!(finding.replacement, None);
        assert_eq!(finding.deadline, None);
    }

    #[test]
    fn sorts_ids_with_the_javascript_collation() {
        let finding = |id: &str| DetectorFinding {
            id: id.to_owned(),
            rule_id: "r".into(),
            title: "t".into(),
            summary: "s".into(),
            severity: Severity::High,
            confidence: None,
            location: SourceLocation {
                path: "a".into(),
                line: Some(1.0),
                column: None,
                json_pointer: None,
            },
            dependency_path: None,
            replacement: None,
            requires: None,
            deadline: None,
            support: None,
            sources: Vec::new(),
            advisory_ids: None,
            usages: None,
            impact: None,
            migration: None,
            effort: None,
            packages: None,
            affected_packages: None,
        };
        let sorted = |ids: &[&str]| {
            let mut findings = ids.iter().map(|id| finding(id)).collect::<Vec<_>>();
            sort_findings(&mut findings).unwrap();
            findings.into_iter().map(|item| item.id).collect::<Vec<_>>()
        };
        assert_eq!(sorted(&["a:b", "a_b"]), ["a_b", "a:b"]);
        assert_eq!(sorted(&["z", "²"]), ["²", "z"]);
        assert_eq!(sorted(&["g", "ｆ"]), ["ｆ", "g"]);
        assert_eq!(sorted(&["é", "ｅ", "e"]), ["e", "ｅ", "é"]);
        assert_eq!(sorted(&["2\u{0301}", "²", "2"]), ["2", "²", "2\u{0301}"]);
        assert_eq!(sorted(&["①", "1"]), ["1", "①"]);
        assert_eq!(sorted(&["١", "1"]), ["١", "1"]);
        assert_eq!(sorted(&["1", "١"]), ["1", "١"]);
        assert_eq!(
            sorted(&["a\u{0327}\u{0301}", "a\u{0301}\u{0327}"]),
            ["a\u{0327}\u{0301}", "a\u{0301}\u{0327}"]
        );
        assert_eq!(
            sorted(&["a\u{0301}\u{0327}", "a\u{0327}\u{0301}"]),
            ["a\u{0301}\u{0327}", "a\u{0327}\u{0301}"]
        );
        assert_eq!(sorted(&["\u{0301}a", "a"]), ["a", "\u{0301}a"]);
    }
}
