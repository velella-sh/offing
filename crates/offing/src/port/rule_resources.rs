//! Port of `src/rule-resources.ts`.

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError};

const RULE_SCHEMA_VERSION: &str = "ebb.rule.v1";
const RULE_URI_PREFIX: &str = "offing://rules/";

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

/// `reportLifecycleEvent` keeps the published report categories.
fn report_lifecycle_event(event: &Value) -> Value {
    if matches!(
        event.as_str(),
        Some("end-of-active-support" | "end-of-extended-support")
    ) {
        Value::String("end-of-support".into())
    } else {
        event.clone()
    }
}

/// ```typescript
/// ruleUri(id: string): string
/// ```
pub fn rule_uri(id: &str) -> CoreResult<String> {
    Ok(format!("{RULE_URI_PREFIX}{id}"))
}

/// ```typescript
/// toRuleDocument(rule: RegistryV2Rule): RuleDocument
/// ```
pub fn to_rule_document(rule: &Value) -> CoreResult<Value> {
    if rule.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'id')",
        ));
    }
    let mut document = Map::new();
    document.insert(
        "schemaVersion".into(),
        Value::String(RULE_SCHEMA_VERSION.into()),
    );
    for field in ["id", "ecosystem", "purl"] {
        if let Some(value) = rule.get(field) {
            document.insert(field.into(), value.clone());
        }
    }
    if let Some(value) = rule.get("vers") {
        document.insert("affectedVersions".into(), value.clone());
    }
    if let Some(value) = rule.get("event") {
        document.insert("event".into(), report_lifecycle_event(value));
    }
    for field in ["severity", "title", "summary"] {
        if let Some(value) = rule.get(field) {
            document.insert(field.into(), value.clone());
        }
    }
    if truthy(rule.get("replacement")) {
        document.insert(
            "replacement".into(),
            rule.get("replacement").cloned().unwrap_or(Value::Null),
        );
    }
    if truthy(rule.get("deadline")) {
        document.insert(
            "deadline".into(),
            rule.get("deadline").cloned().unwrap_or(Value::Null),
        );
    }
    if let Some(value) = rule.get("sources") {
        document.insert("sources".into(), value.clone());
    }
    let mut provenance = Map::new();
    match rule.get("provenance") {
        None => {
            return Err(JsError::type_error(
                "Cannot read properties of undefined (reading 'observedAt')",
            ));
        }
        Some(Value::Null) => {
            return Err(JsError::type_error(
                "Cannot read properties of null (reading 'observedAt')",
            ));
        }
        Some(Value::Object(map)) => {
            for field in ["observedAt", "reviewedAt", "reviewer"] {
                if let Some(value) = map.get(field) {
                    provenance.insert(field.into(), value.clone());
                }
            }
        }
        Some(_) => {}
    }
    document.insert("provenance".into(), Value::Object(provenance));
    if truthy(rule.get("migration")) {
        document.insert(
            "migration".into(),
            rule.get("migration").cloned().unwrap_or(Value::Null),
        );
    }
    Ok(Value::Object(document))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rule() -> Value {
        json!({
            "id": "npm.package.request.deprecated",
            "ecosystem": "npm",
            "purl": "pkg:npm/request",
            "vers": "vers:npm/<2.88.2",
            "event": "deprecated",
            "severity": "medium",
            "title": "request is deprecated",
            "summary": "request is no longer maintained.",
            "replacement": "undici",
            "deadline": "2026-12-31",
            "sources": [{ "title": "Source", "url": "https://example.com" }],
            "provenance": {
                "observedAt": "2026-01-01",
                "reviewedAt": "2026-01-02",
                "reviewer": "maintainer"
            },
            "migration": {
                "constraints": ["Node 18+"],
                "steps": [{ "id": "s1", "title": "Swap", "instructions": "Use fetch", "targets": "all" }],
                "verification": [{ "command": "npm test", "purpose": "tests pass" }]
            },
            "x-npm": { "internal": true }
        })
    }

    #[test]
    fn rule_uri_uses_the_offing_scheme() {
        assert_eq!(
            rule_uri("npm.package.request.deprecated").unwrap(),
            "offing://rules/npm.package.request.deprecated"
        );
    }

    #[test]
    fn document_has_the_exact_field_order_and_omits_internal_fields() {
        let document = to_rule_document(&rule()).unwrap();
        let keys: Vec<&str> = document
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            [
                "schemaVersion",
                "id",
                "ecosystem",
                "purl",
                "affectedVersions",
                "event",
                "severity",
                "title",
                "summary",
                "replacement",
                "deadline",
                "sources",
                "provenance",
                "migration"
            ]
        );
        assert_eq!(document["schemaVersion"], "ebb.rule.v1");
        assert_eq!(document["affectedVersions"], "vers:npm/<2.88.2");
        assert!(document.get("x-npm").is_none());
        assert_eq!(document["provenance"]["reviewedAt"], "2026-01-02");
    }

    #[test]
    fn optional_fields_are_omitted_and_support_phases_use_end_of_support() {
        let minimal = json!({
            "id": "pkg.rule",
            "ecosystem": "pypi",
            "purl": "pkg:pypi/example",
            "vers": "vers:pypi/*",
            "event": "end-of-active-support",
            "severity": "low",
            "title": "T",
            "summary": "S",
            "replacement": "",
            "deadline": null,
            "sources": [],
            "provenance": { "observedAt": "2026-01-01", "reviewedAt": "2026-01-01", "reviewer": "r" }
        });
        let document = to_rule_document(&minimal).unwrap();
        assert_eq!(document["event"], "end-of-support");
        assert!(document.get("replacement").is_none());
        assert!(document.get("deadline").is_none());
        assert!(document.get("migration").is_none());
        let extended = json!({
            "id": "pkg.rule", "ecosystem": "pypi", "purl": "pkg:pypi/example",
            "vers": "vers:pypi/*", "event": "end-of-extended-support",
            "severity": "low", "title": "T", "summary": "S", "sources": [],
            "provenance": {}
        });
        assert_eq!(
            to_rule_document(&extended).unwrap()["event"],
            "end-of-support"
        );
        let deprecated = json!({
            "id": "pkg.rule", "ecosystem": "pypi", "purl": "pkg:pypi/example",
            "vers": "vers:pypi/*", "event": "deprecated",
            "severity": "low", "title": "T", "summary": "S", "sources": [],
            "provenance": {}
        });
        assert_eq!(
            to_rule_document(&deprecated).unwrap()["event"],
            "deprecated"
        );
    }

    #[test]
    fn malformed_rule_reports_an_error() {
        assert_eq!(
            to_rule_document(&Value::Null).unwrap_err().name,
            "TypeError"
        );
        let missing = json!({ "id": "r", "sources": [] });
        assert_eq!(to_rule_document(&missing).unwrap_err().name, "TypeError");
    }
}
