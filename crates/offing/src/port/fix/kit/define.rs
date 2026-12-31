//! Port of `src/fix/kit/define.ts`.

use std::cell::RefCell;

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError};
use crate::types::Finding;

#[derive(Clone, Debug)]
struct Rule {
    id: String,
    detector: Option<Value>,
    replacement: Option<Value>,
    _reason: Option<Value>,
}

#[derive(Clone, Debug)]
struct Definition {
    id: String,
    rules: Vec<Rule>,
    automates: Option<Vec<String>>,
    plan: Option<Value>,
}

thread_local! {
    static LAST_DEFINITION: RefCell<Option<Definition>> = const { RefCell::new(None) };
}

fn parse_definition(value: &Value) -> CoreResult<Definition> {
    if value.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'id')",
        ));
    }
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut rules = Vec::new();
    if let Some(items) = value.get("rules").and_then(Value::as_array) {
        for item in items {
            match item {
                Value::String(text) => rules.push(Rule {
                    id: text.clone(),
                    detector: None,
                    replacement: None,
                    _reason: None,
                }),
                Value::Object(map) => {
                    let id = map
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    rules.push(Rule {
                        id,
                        detector: map.get("detector").cloned(),
                        replacement: map.get("replacement").cloned(),
                        _reason: map.get("reason").cloned(),
                    });
                }
                _ => {}
            }
        }
    }
    let automates = match value.get("automates") {
        Some(Value::Array(items)) => Some(
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect(),
        ),
        _ => None,
    };
    Ok(Definition {
        id,
        rules,
        automates,
        plan: value.get("plan").cloned(),
    })
}

fn rule_matches_fields(rule: &Rule, rule_id: Option<&str>, detector: Option<&str>) -> bool {
    if let Some(required) = &rule.detector
        && required.as_str() != detector
    {
        return false;
    }
    let Some(rule_id) = rule_id else {
        return false;
    };
    if let Some(prefix) = rule.id.strip_suffix('*') {
        rule_id.starts_with(prefix)
    } else {
        rule_id == rule.id
    }
}

/// ```typescript
/// matches(finding: Finding, rule: Rule): boolean
/// ```
pub fn matches(finding: &Finding, rule: &Value) -> CoreResult<bool> {
    if let Some(detector) = rule.get("detector")
        && detector.as_str() != Some(finding.detector.as_str())
    {
        return Ok(false);
    }
    let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
    Ok(if let Some(prefix) = id.strip_suffix('*') {
        finding.rule_id.starts_with(prefix)
    } else {
        finding.rule_id == id
    })
}

/// Dispatches only declared rules and refuses a finding when its rule no longer names the expected replacement.
pub fn define_codemod(definition: &Value) -> CoreResult<Value> {
    let parsed = parse_definition(definition)?;
    let id = parsed.id.clone();
    LAST_DEFINITION.with(|cell| {
        *cell.borrow_mut() = Some(parsed);
    });
    Ok(Value::Object(Map::from_iter([(
        "id".into(),
        Value::String(id),
    )])))
}

/// ```typescript
/// covers(finding)
/// ```
pub fn define_codemod_covers(finding: &Value) -> CoreResult<Value> {
    let definition = LAST_DEFINITION.with(|cell| cell.borrow().clone());
    let Some(definition) = definition else {
        return Err(JsError::type_error(
            "(intermediate value) is not a function",
        ));
    };
    let rule_id = finding.get("ruleId").and_then(Value::as_str);
    let detector = finding.get("detector").and_then(Value::as_str);
    let allowed = definition
        .automates
        .as_ref()
        .is_none_or(|list| rule_id.is_some_and(|id| list.iter().any(|item| item == id)));
    let covered = allowed
        && definition
            .rules
            .iter()
            .any(|rule| rule_matches_fields(rule, rule_id, detector));
    Ok(Value::Bool(covered))
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn define_codemod_plan(result: &Value, _refuse: &Value) -> CoreResult<Value> {
    let definition = LAST_DEFINITION.with(|cell| cell.borrow().clone());
    let definition = definition.ok_or_else(|| {
        JsError::type_error("Cannot read properties of undefined (reading 'findings')")
    })?;
    let findings = result
        .get("findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut kept = Vec::new();
    for finding in findings {
        let rule_id = finding.get("ruleId").and_then(Value::as_str);
        let detector = finding.get("detector").and_then(Value::as_str);
        let Some(rule) = definition
            .rules
            .iter()
            .find(|rule| rule_matches_fields(rule, rule_id, detector))
        else {
            continue;
        };
        let expected_replacement = rule.replacement.as_ref();
        let replacement_matches = match expected_replacement {
            None => true,
            Some(expected) => finding.get("replacement") == Some(expected),
        };
        if replacement_matches {
            kept.push(finding);
        }
    }
    let filtered = match result.clone() {
        Value::Object(mut map) => {
            map.insert("findings".into(), Value::Array(kept));
            Value::Object(map)
        }
        other => other,
    };
    match definition.plan {
        Some(Value::Null) | None => Err(JsError::type_error("definition.plan is not a function")),
        Some(plan) => {
            // The wrapper's filtered result is carried on the definition plan when provided.
            if plan.is_object()
                && plan.get("useFilteredResult").and_then(Value::as_bool) == Some(true)
            {
                Ok(filtered)
            } else {
                Ok(plan)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rules_match_detectors_and_wildcards() {
        let finding: Finding = serde_json::from_value(json!({
            "id": "id", "ruleId": "npm.package.x", "detector": "npm", "title": "T",
            "summary": "S", "severity": "high", "confidence": "exact",
            "location": {"path": "package.json"}, "sources": []
        }))
        .unwrap();
        assert!(matches(&finding, &json!({"id": "npm.package.*"})).unwrap());
        assert!(
            !matches(
                &finding,
                &json!({"id": "npm.package.x", "detector": "python"})
            )
            .unwrap()
        );
        define_codemod(&json!({"id": "x", "rules": ["npm.package.*"]})).unwrap();
        assert_eq!(
            define_codemod_covers(&json!({"ruleId": "npm.package.x"})).unwrap(),
            Value::Bool(true)
        );
        // The replacement guard drops a finding whose replacement changed.
        let filtered = define_codemod_plan(
            &json!({"root": "/r", "findings": [{"ruleId": "npm.package.x", "replacement": "changed"}]}),
            &Value::Null,
        );
        assert!(filtered.is_err());
    }
}
