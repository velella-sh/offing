//! Port of `src/detectors/python/rules.ts`.

use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::required::{CoreResult, JsError};
use serde_json::Value;

pub fn prepare_rules(registry_rules: &[Value]) -> CoreResult<Vec<Value>> {
    let mut result = Vec::new();
    for rule in registry_rules {
        if !is_component_impact_rule(rule)? {
            continue;
        }
        let has_symbol = rule
            .get("usage")
            .and_then(Value::as_array)
            .is_some_and(|matchers| {
                matchers
                    .iter()
                    .any(|matcher| matcher.get("kind").and_then(Value::as_str) == Some("symbol"))
            });
        if has_symbol {
            continue;
        }
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let parsed =
            velella_ebb::purl::parse_purl(purl).map_err(|error| JsError::error(error.message))?;
        if parsed.kind == "pypi" {
            let mut package_rule = rule.clone();
            if let Some(object) = package_rule.as_object_mut() {
                object.insert("kind".to_owned(), Value::String("package".to_owned()));
                object.insert("package".to_owned(), Value::String(parsed.name.clone()));
            }
            result.push(package_rule);
            continue;
        }
        let hints = rule.get("x-python");
        let kind = hints
            .and_then(|hints| hints.get("kind"))
            .and_then(Value::as_str);
        let maximum = hints
            .and_then(|hints| hints.get("maximumVersion"))
            .and_then(Value::as_str);
        if kind != Some("runtime") {
            continue;
        }
        let Some(maximum) = maximum else {
            continue;
        };
        let scheduled = hints
            .and_then(|hints| hints.get("scheduled"))
            .and_then(Value::as_bool)
            == Some(true);
        let mut runtime_rule = rule.clone();
        if let Some(object) = runtime_rule.as_object_mut() {
            object.insert("kind".to_owned(), Value::String("runtime".to_owned()));
            object.insert(
                "maximumVersion".to_owned(),
                Value::String(maximum.to_owned()),
            );
            object.insert("scheduled".to_owned(), Value::Bool(scheduled));
        }
        result.push(runtime_rule);
    }
    Ok(result)
}

pub fn load_rules() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/python.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    prepare_rules(&rules)
}
