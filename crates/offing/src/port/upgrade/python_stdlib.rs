//! Port of `src/upgrade/python-stdlib.ts`.

use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError};
use crate::port::source_files::has_source_files;
use crate::types::{
    MigrationImpactLevel, SourceLanguage, SourceLocation, SourceUsageAnalysis, SourceUsageContract,
    UsageMatcher,
};
use serde_json::{Map, Value};
use velella_ebb::vers::vers_contains_str;

const ID: &str = "python-stdlib";
const PYTHON_PURL: &str = "pkg:generic/python";

/// A removed standard-library API is a blocker; a deprecated one is a warning.
pub fn level_for(rule: &Value) -> CoreResult<Option<Value>> {
    match rule.get("event").and_then(Value::as_str) {
        Some("removed") => Ok(Some(Value::String("blocker".to_owned()))),
        Some("deprecated") => Ok(Some(Value::String("warning".to_owned()))),
        _ => Ok(None),
    }
}

/// True when the target release is inside the rule's range.
pub fn applies_to_target(rule: &Value, target: &Value) -> CoreResult<bool> {
    let version = target
        .as_str()
        .or_else(|| target.get("version").and_then(Value::as_str))
        .unwrap_or("");
    let Some(vers) = rule.get("vers").and_then(Value::as_str) else {
        return Ok(false);
    };
    Ok(vers_contains_str(vers, version).unwrap_or(false))
}

fn root_text(root: &Value) -> CoreResult<&str> {
    root.as_str()
        .or_else(|| root.get("root").and_then(Value::as_str))
        .or_else(|| root.get("path").and_then(Value::as_str))
        .ok_or_else(|| JsError::type_error("root must be a path string"))
}

/// Whether the repository contains Python source.
pub fn applies(root: &Value) -> CoreResult<Value> {
    let root = root_text(root)?;
    Ok(Value::Bool(has_source_files(
        root,
        &SourceLanguage::Python,
        None,
    )?))
}

fn matching_rules(target: &Value) -> CoreResult<Vec<Value>> {
    let registry = load_data_file("registry/python.json")?;
    let mut matching = Vec::new();
    for rule in registry
        .get("rules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let purl_ok = rule.get("purl").and_then(Value::as_str) == Some(PYTHON_PURL);
        let usage_ok = rule
            .get("usage")
            .and_then(Value::as_array)
            .is_some_and(|usage| {
                usage.iter().any(|matcher| {
                    matcher.get("language").and_then(Value::as_str) == Some("python")
                })
            });
        if purl_ok && usage_ok && level_for(rule)?.is_some() && applies_to_target(rule, target)? {
            matching.push(rule.clone());
        }
    }
    Ok(matching)
}

fn contracts_for(rules: &[Value]) -> CoreResult<Vec<SourceUsageContract>> {
    let mut contracts = Vec::new();
    for rule in rules {
        let id = rule
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| JsError::error("rule id missing"))?
            .to_owned();
        let usage = rule.get("usage").and_then(Value::as_array);
        let Some(usage) = usage else { continue };
        let matchers: Vec<UsageMatcher> = serde_json::from_value(Value::Array(usage.clone()))
            .map_err(|error| JsError::error(error.to_string()))?;
        contracts.push(SourceUsageContract { id, matchers });
    }
    Ok(contracts)
}

fn issues_from(rules: &[Value], analyses: &[SourceUsageAnalysis]) -> CoreResult<Vec<Value>> {
    let by_rule: Map<String, Value> = rules
        .iter()
        .filter_map(|rule| {
            let id = rule.get("id")?.as_str()?.to_owned();
            Some((id, rule.clone()))
        })
        .collect();
    let mut issues = Vec::new();
    for analysis in analyses {
        let Some(rule) = by_rule.get(&analysis.contract_id) else {
            continue;
        };
        let level = if rule.get("event").and_then(Value::as_str) == Some("removed") {
            "blocker"
        } else {
            "warning"
        };
        let reason = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        for usage in &analysis.usages {
            let mut issue = Map::new();
            issue.insert("analyzer".to_owned(), Value::String(ID.to_owned()));
            issue.insert("level".to_owned(), Value::String(level.to_owned()));
            issue.insert("subject".to_owned(), Value::String(usage.symbol.clone()));
            issue.insert(
                "path".to_owned(),
                Value::String(usage.location.path.clone()),
            );
            if let Some(line) = usage.location.line {
                issue.insert(
                    "line".to_owned(),
                    Value::Number(
                        serde_json::Number::from_f64(line)
                            .unwrap_or_else(|| serde_json::Number::from(0)),
                    ),
                );
            }
            issue.insert("reason".to_owned(), Value::String(reason.to_owned()));
            issue.insert(
                "evidence".to_owned(),
                serde_json::json!({"kind": "rule", "value": rule_id}),
            );
            issues.push(Value::Object(issue));
        }
    }
    Ok(issues)
}

pub type SourceUsageBoundary<'a> =
    dyn Fn(&str, &[SourceUsageContract]) -> CoreResult<Vec<SourceUsageAnalysis>> + 'a;

/// Runs the analyzer against an injected source-usage boundary answer. Tests use this until
/// Source Usage (Wave 2) is wired in.
pub fn analyze_with<'a>(
    root: &Value,
    target: &Value,
    analyze_source_usage: &SourceUsageBoundary<'a>,
) -> CoreResult<Vec<Value>> {
    let root = root_text(root)?;
    let rules = matching_rules(target)?;
    if rules.is_empty() {
        return Ok(Vec::new());
    }
    let contracts = contracts_for(&rules)?;
    let analyses = analyze_source_usage(root, &contracts)?;
    issues_from(&rules, &analyses)
}

/// Port entry point. Production wiring of `src/source-usage.ts` is deferred until Wave 2; this
/// calls an explicitly injected boundary when one is available and otherwise returns that seam error.
pub fn analyze(root: &Value, target: &Value) -> CoreResult<Value> {
    let issues = analyze_with(root, target, &|_, _| {
        Err(JsError::error(
            "source usage analysis boundary is deferred until Wave 2",
        ))
    })?;
    Ok(Value::Array(issues))
}

/// Adapter for a recorded boundary answer when tests call the analyzer through a plain JSON input.
pub fn analyze_with_recorded(
    _root: &str,
    target_version: &str,
    analyses: &[Value],
) -> CoreResult<Vec<Value>> {
    let rules = matching_rules(&serde_json::json!({"version": target_version}))?;
    let analyses: Vec<SourceUsageAnalysis> = analyses
        .iter()
        .cloned()
        .map(serde_json::from_value)
        .collect::<Result<_, _>>()
        .map_err(|error| JsError::error(error.to_string()))?;
    issues_from(&rules, &analyses)
}

#[allow(dead_code)]
fn _unused_types(_: Option<MigrationImpactLevel>, _: Option<SourceLocation>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn levels_follow_events() {
        assert_eq!(
            level_for(&json!({"event": "removed"})).unwrap(),
            Some(json!("blocker"))
        );
        assert_eq!(
            level_for(&json!({"event": "deprecated"})).unwrap(),
            Some(json!("warning"))
        );
        assert_eq!(level_for(&json!({"event": "end-of-life"})).unwrap(), None);
    }

    #[test]
    fn target_range_uses_vers_contains() {
        let rule = json!({"vers": "vers:pypi/>=3.13"});
        assert!(applies_to_target(&rule, &json!({"version": "3.13"})).unwrap());
        assert!(!applies_to_target(&rule, &json!({"version": "3.12"})).unwrap());
        assert!(!applies_to_target(&json!({"vers": "bad"}), &json!({"version": "3.13"})).unwrap());
    }

    #[test]
    fn keeps_the_source_usage_boundary_injectable() {
        let analyses = json!([{
            "contractId": "python.symbol.datetime.utcnow",
            "usages": [{
                "kind": "symbol",
                "language": "python",
                "symbol": "datetime.datetime.utcnow",
                "location": {"path": "app.py", "line": 2},
                "excerpt": "value = datetime.utcnow()"
            }],
            "impact": {"usageCount": 1, "affectedFiles": 1, "level": "none"}
        }]);
        let issues = analyze_with(
            &json!("/repo"),
            &json!({"version": "3.12"}),
            &|root, contracts| {
                assert_eq!(root, "/repo");
                assert!(
                    contracts
                        .iter()
                        .any(|contract| contract.id == "python.symbol.datetime.utcnow")
                );
                Ok(vec![serde_json::from_value(analyses[0].clone()).unwrap()])
            },
        )
        .unwrap();
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0]["analyzer"], "python-stdlib");
        assert_eq!(issues[0]["path"], "app.py");
        let error = analyze(&json!("/repo"), &json!({"version": "3.12"})).unwrap_err();
        assert!(error.message.contains("deferred until Wave 2"));
    }
}
