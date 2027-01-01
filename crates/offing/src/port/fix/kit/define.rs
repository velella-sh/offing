//! Port of `src/fix/kit/define.ts`.
//!
//! The TypeScript function wraps a JavaScript `plan(result, refuse)` callback. That callback cannot
//! be carried through the JSON boundary, so this port stores each definition under an explicit
//! handle returned by `define_codemod`; `define_codemod_plan_with_refuse` accepts a Rust callback
//! for `refuse`, and a definition's `plan` is a JSON descriptor (an array of patches or
//! `{"useFilteredResult": true}`) until the Rust codemod packages supply real plan functions.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError};
use crate::types::Finding;

#[derive(Clone, Debug)]
struct Rule {
    id: String,
    detector: Option<Value>,
    replacement: Option<Value>,
    reason: Option<Value>,
}

#[derive(Clone, Debug)]
struct Definition {
    id: String,
    rules: Vec<Rule>,
    automates: Option<Vec<String>>,
    plan: Option<Value>,
}

static DEFINITIONS: LazyLock<Mutex<HashMap<u64, Definition>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);
static LAST_HANDLE: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static LAST_REFUSALS: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

const DEFAULT_REFUSAL: &str = "The rule no longer names the replacement this codemod expects.";

fn parse_definition(value: &Value) -> CoreResult<Definition> {
    if value.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'rules')",
        ));
    }
    let Some(object) = value.as_object() else {
        return Err(JsError::type_error(
            "Cannot read properties of undefined (reading 'map')",
        ));
    };
    let items = match object.get("rules") {
        None => {
            return Err(JsError::type_error(
                "Cannot read properties of undefined (reading 'map')",
            ));
        }
        Some(Value::Null) => {
            return Err(JsError::type_error(
                "Cannot read properties of null (reading 'map')",
            ));
        }
        Some(Value::Array(items)) => items,
        Some(_) => {
            return Err(JsError::type_error(
                "definition.rules.map is not a function",
            ));
        }
    };
    let id = object
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut rules = Vec::new();
    for item in items {
        match item {
            Value::String(text) => rules.push(Rule {
                id: text.clone(),
                detector: None,
                replacement: None,
                reason: None,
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
                    reason: map.get("reason").cloned(),
                });
            }
            _ => {}
        }
    }
    let automates = match object.get("automates") {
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
        plan: object.get("plan").cloned(),
    })
}
fn rule_matches_fields(rule: &Rule, rule_id: Option<&str>, detector: Option<&str>) -> bool {
    if let Some(required) = &rule.detector {
        let Some(required) = required.as_str() else {
            return false;
        };
        if Some(required) != detector {
            return false;
        }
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

type CodemodPlan = dyn Fn(&Value, &mut dyn FnMut(&Value, &str)) -> CoreResult<Value> + Send + Sync;

/// Native codemod definition that keeps its callable `plan(result, refuse)`.
pub struct NativeCodemod {
    id: String,
    rules: Vec<Rule>,
    automates: Option<Vec<String>>,
    plan: Box<CodemodPlan>,
}

impl NativeCodemod {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn covers(&self, finding: &Value) -> CoreResult<bool> {
        covers_rules(&self.rules, self.automates.as_ref(), finding)
    }

    /// Filters the scan result by declared rules, then calls the definition's plan with the
    /// filtered result and refusal callback.
    pub fn plan(&self, result: &Value, refuse: &mut dyn FnMut(&Value, &str)) -> CoreResult<Value> {
        let filtered = filter_plan_result(&self.rules, result, refuse)?;
        (self.plan)(&filtered, refuse)
    }
}

/// Defines a native codemod whose plan receives the filtered scan result and refusal callback.
pub fn define_codemod_native<F>(definition: &Value, plan: F) -> CoreResult<NativeCodemod>
where
    F: Fn(&Value, &mut dyn FnMut(&Value, &str)) -> CoreResult<Value> + Send + Sync + 'static,
{
    let parsed = parse_definition(definition)?;
    Ok(NativeCodemod {
        id: parsed.id,
        rules: parsed.rules,
        automates: parsed.automates,
        plan: Box::new(plan),
    })
}

/// Dispatches only declared rules and refuses a finding when its rule no longer names the expected replacement.
// shortcut: the JSON adapter carries no Rust closure; native codemods use `define_codemod_native`,
// while this handle entry point keeps JSON plan descriptors for baseline replay.
pub fn define_codemod(definition: &Value) -> CoreResult<Value> {
    let parsed = parse_definition(definition)?;
    let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    let id = parsed.id.clone();
    DEFINITIONS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(handle, parsed);
    LAST_HANDLE.store(handle, Ordering::Relaxed);
    Ok(Value::Object(Map::from_iter([
        ("id".into(), Value::String(id)),
        ("handle".into(), Value::from(handle)),
    ])))
}

fn handle_of(fixer: &Value) -> Option<u64> {
    fixer
        .get("handle")
        .and_then(Value::as_u64)
        .or_else(|| fixer.as_u64())
}

fn definition_for(fixer: Option<&Value>) -> Option<Definition> {
    let handle = match fixer {
        Some(value) if !value.is_null() => handle_of(value)?,
        _ => {
            let handle = LAST_HANDLE.load(Ordering::Relaxed);
            if handle == 0 {
                return None;
            }
            handle
        }
    };
    DEFINITIONS.lock().ok()?.get(&handle).cloned()
}

/// ```typescript
/// covers(finding)
/// ```
pub fn define_codemod_covers(finding: &Value) -> CoreResult<Value> {
    define_codemod_covers_for(&Value::Null, finding)
}

fn covers_rules(
    rules: &[Rule],
    automates: Option<&Vec<String>>,
    finding: &Value,
) -> CoreResult<bool> {
    let rule_id = finding.get("ruleId").and_then(Value::as_str);
    let detector = finding.get("detector").and_then(Value::as_str);
    let allowed =
        automates.is_none_or(|list| rule_id.is_some_and(|id| list.iter().any(|item| item == id)));
    Ok(allowed
        && rules
            .iter()
            .any(|rule| rule_matches_fields(rule, rule_id, detector)))
}

/// `covers(finding)` for one definition handle returned by `define_codemod`.
pub fn define_codemod_covers_for(fixer: &Value, finding: &Value) -> CoreResult<Value> {
    let definition = definition_for(Some(fixer))
        .ok_or_else(|| JsError::type_error("(intermediate value) is not a function"))?;
    Ok(Value::Bool(covers_rules(
        &definition.rules,
        definition.automates.as_ref(),
        finding,
    )?))
}

fn filter_plan_result(
    rules: &[Rule],
    result: &Value,
    refuse: &mut dyn FnMut(&Value, &str),
) -> CoreResult<Value> {
    if result.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'findings')",
        ));
    }
    let findings = match result.get("findings") {
        None => {
            return Err(JsError::type_error(
                "Cannot read properties of undefined (reading 'filter')",
            ));
        }
        Some(Value::Null) => {
            return Err(JsError::type_error(
                "Cannot read properties of null (reading 'filter')",
            ));
        }
        Some(Value::Array(items)) => items.clone(),
        Some(_) => {
            return Err(JsError::type_error(
                "result.findings.filter is not a function",
            ));
        }
    };
    let mut kept = Vec::new();
    for finding in findings {
        let rule_id = finding.get("ruleId").and_then(Value::as_str);
        let detector = finding.get("detector").and_then(Value::as_str);
        let Some(rule) = rules
            .iter()
            .find(|rule| rule_matches_fields(rule, rule_id, detector))
        else {
            continue;
        };
        let replacement_matches = match rule.replacement.as_ref() {
            None => true,
            Some(expected) => finding.get("replacement") == Some(expected),
        };
        if replacement_matches {
            kept.push(finding);
        } else {
            let reason = rule
                .reason
                .as_ref()
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_REFUSAL);
            refuse(&finding, reason);
        }
    }
    Ok(match result.clone() {
        Value::Object(mut map) => {
            map.insert("findings".into(), Value::Array(kept));
            Value::Object(map)
        }
        _ => Value::Object(Map::from_iter([("findings".into(), Value::Array(kept))])),
    })
}

fn filtered_plan_result(
    definition: &Definition,
    result: &Value,
    refuse: &mut dyn FnMut(&Value, &str),
) -> CoreResult<Value> {
    filter_plan_result(&definition.rules, result, refuse)
}

fn run_plan(
    definition: &Definition,
    result: &Value,
    refuse: &mut dyn FnMut(&Value, &str),
) -> CoreResult<Value> {
    let filtered = filtered_plan_result(definition, result, refuse)?;
    match &definition.plan {
        Some(Value::Array(patches)) => Ok(Value::Array(patches.clone())),
        Some(Value::Object(object))
            if object.get("useFilteredResult").and_then(Value::as_bool) == Some(true) =>
        {
            Ok(filtered)
        }
        _ => Err(JsError::type_error("definition.plan is not a function")),
    }
}

/// ```typescript
/// plan(result, refuse)
/// ```
///
/// `refuse` is retained as a JSON argument for signature compatibility; callers that need the
/// callback semantics use `define_codemod_plan_with_refuse` or read the collected refusals with
/// `define_codemod_take_refusals`.
pub fn define_codemod_plan(result: &Value, refuse: &Value) -> CoreResult<Value> {
    define_codemod_plan_for(&Value::Null, result, refuse)
}

pub fn define_codemod_plan_for(
    fixer: &Value,
    result: &Value,
    _refuse: &Value,
) -> CoreResult<Value> {
    let definition = definition_for(Some(fixer)).ok_or_else(|| {
        JsError::type_error("Cannot read properties of undefined (reading 'findings')")
    })?;
    run_plan(&definition, result, &mut |finding, reason| {
        LAST_REFUSALS.with(|refusals| {
            refusals.borrow_mut().push(serde_json::json!({
                "finding": finding,
                "reason": reason,
            }));
        });
    })
}

/// `plan(result, refuse)` with a real Rust refusal callback.
pub fn define_codemod_plan_with_refuse(
    fixer: &Value,
    result: &Value,
    refuse: &mut dyn FnMut(&Value, &str),
) -> CoreResult<Value> {
    let definition = definition_for(Some(fixer)).ok_or_else(|| {
        JsError::type_error("Cannot read properties of undefined (reading 'findings')")
    })?;
    run_plan(&definition, result, refuse)
}

/// Refusals collected by the JSON `define_codemod_plan` entry point since the last call.
pub fn define_codemod_take_refusals() -> CoreResult<Value> {
    LAST_REFUSALS.with(|refusals| {
        let collected = std::mem::take(&mut *refusals.borrow_mut());
        Ok(Value::Array(collected))
    })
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
        let fixer = define_codemod(&json!({
            "id": "x",
            "rules": [{"id": "npm.package.*", "replacement": "next"}],
            "plan": {"useFilteredResult": true}
        }))
        .unwrap();
        assert_eq!(
            define_codemod_covers_for(&fixer, &json!({"ruleId": "npm.package.x"})).unwrap(),
            Value::Bool(true)
        );
        let _ = define_codemod_take_refusals().unwrap();
        let filtered = define_codemod_plan_for(
            &fixer,
            &json!({"root": "/r", "findings": [{"ruleId": "npm.package.x", "replacement": "changed"}]}),
            &Value::Null,
        )
        .unwrap();
        assert_eq!(filtered["findings"], json!([]));
        let refusals = define_codemod_take_refusals().unwrap();
        assert_eq!(refusals.as_array().unwrap().len(), 1);
        assert_eq!(
            refusals[0]["reason"],
            "The rule no longer names the replacement this codemod expects."
        );
    }

    #[test]
    fn reports_baseline_shape_errors_and_survives_moving_threads() {
        assert_eq!(
            define_codemod(&Value::Null).unwrap_err().message,
            "Cannot read properties of null (reading 'rules')"
        );
        assert_eq!(
            define_codemod(&json!({"id": "x"})).unwrap_err().message,
            "Cannot read properties of undefined (reading 'map')"
        );
        assert_eq!(
            define_codemod(&json!({"id": "x", "rules": 3}))
                .unwrap_err()
                .message,
            "definition.rules.map is not a function"
        );
        let fixer = define_codemod(&json!({
            "id": "threaded",
            "rules": ["npm.x"],
            "plan": {"useFilteredResult": true}
        }))
        .unwrap();
        let handle = fixer.clone();
        let covered = std::thread::spawn(move || {
            define_codemod_covers_for(&handle, &json!({"ruleId": "npm.x"})).unwrap()
        })
        .join()
        .unwrap();
        assert_eq!(covered, Value::Bool(true));
        let error = define_codemod_plan_for(&fixer, &json!({}), &Value::Null).unwrap_err();
        assert_eq!(
            error.message,
            "Cannot read properties of undefined (reading 'filter')"
        );
        assert_eq!(
            define_codemod(&json!({"id": "x", "rules": ["npm.x"]}))
                .and_then(|handle| define_codemod_plan_for(&handle, &Value::Null, &Value::Null))
                .unwrap_err()
                .message,
            "Cannot read properties of null (reading 'findings')"
        );
    }

    #[test]
    fn definitions_keep_independent_handles_and_refuse_with_reason() {
        let first = define_codemod(&json!({
            "id": "first",
            "rules": [{"id": "npm.first", "replacement": "next", "reason": "Now next."}],
            "plan": {"useFilteredResult": true}
        }))
        .unwrap();
        let second = define_codemod(&json!({
            "id": "second",
            "rules": ["python.second"],
            "plan": {"useFilteredResult": true}
        }))
        .unwrap();
        assert!(first != second);
        assert_eq!(
            define_codemod_covers_for(&first, &json!({"ruleId": "npm.first"})).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            define_codemod_covers_for(&second, &json!({"ruleId": "npm.first"})).unwrap(),
            Value::Bool(false)
        );
        let mut refused = Vec::new();
        let mut callback = |finding: &Value, reason: &str| {
            refused.push((finding["ruleId"].clone(), reason.to_owned()));
        };
        let result = define_codemod_plan_with_refuse(
            &first,
            &json!({"findings": [{"ruleId": "npm.first", "replacement": "old"}]}),
            &mut callback,
        )
        .unwrap();
        assert_eq!(result["findings"], json!([]));
        assert_eq!(refused, vec![(json!("npm.first"), "Now next.".to_owned())]);
        let missing = define_codemod(&json!({"id": "missing", "rules": ["npm.first"]})).unwrap();
        assert_eq!(
            define_codemod_plan_for(&missing, &json!({"findings": []}), &Value::Null)
                .unwrap_err()
                .message,
            "definition.plan is not a function"
        );
    }

    #[test]
    fn native_plan_keeps_the_definition_callable_and_filters_in_order() {
        let first = define_codemod_native(
            &json!({
                "id": "first",
                "rules": [
                    {"id": "npm.*", "replacement": "one", "reason": "first rule refuses"},
                    {"id": "npm.x", "replacement": "two", "reason": "second rule"}
                ],
                "automates": ["npm.x", "npm.y"]
            }),
            |filtered, refuse| {
                let patches: Vec<Value> = filtered["findings"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|finding| {
                        json!({
                            "path": "package.json",
                            "ruleId": finding["ruleId"],
                            "replacement": finding["replacement"]
                        })
                    })
                    .collect();
                refuse(&json!({"ruleId": "inside-plan"}), "plan refusal");
                Ok(Value::Array(patches))
            },
        )
        .unwrap();
        let second = define_codemod_native(
            &json!({"id": "second", "rules": ["python.x"]}),
            |_filtered, _refuse| Ok(json!([{"path": "app.py"}])),
        )
        .unwrap();
        assert_eq!(first.id(), "first");
        assert_eq!(second.id(), "second");
        assert!(first.covers(&json!({"ruleId": "npm.x"})).unwrap());
        assert!(!first.covers(&json!({"ruleId": "npm.z"})).unwrap());
        assert!(!second.covers(&json!({"ruleId": "npm.x"})).unwrap());
        assert!(second.covers(&json!({"ruleId": "python.x"})).unwrap());

        let mut refusals = Vec::new();
        let mut refuse = |finding: &Value, reason: &str| {
            refusals.push((
                finding["ruleId"].as_str().unwrap_or("").to_owned(),
                reason.to_owned(),
            ));
        };
        let patches = first
            .plan(
                &json!({"root": "/r", "findings": [
                    {"ruleId": "npm.x", "replacement": "changed"},
                    {"ruleId": "npm.y", "replacement": "one"},
                    {"ruleId": "other", "replacement": "changed"}
                ]}),
                &mut refuse,
            )
            .unwrap();
        assert_eq!(
            patches,
            json!([{"path": "package.json", "ruleId": "npm.y", "replacement": "one"}])
        );
        assert_eq!(
            refusals,
            vec![
                ("npm.x".to_owned(), "first rule refuses".to_owned()),
                ("inside-plan".to_owned(), "plan refusal".to_owned())
            ]
        );

        let patches = second
            .plan(
                &json!({"findings": [{"ruleId": "python.x"}]}),
                &mut |_, _| panic!("filter should not refuse a matching rule"),
            )
            .unwrap();
        assert_eq!(patches, json!([{"path": "app.py"}]));
    }
}
