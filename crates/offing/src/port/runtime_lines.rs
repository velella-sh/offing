//! Port of `src/runtime-lines.ts`.

use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError};
use serde_json::{Map, Value};
use std::sync::Arc;
use velella_ebb::pick_version::{SupportedVersionsOptions, supported_versions};
use velella_ebb::rule_match::Rule;
use velella_ebb::types::registry::RegistryRule;

struct ScheduleDefinition {
    registry: &'static str,
    purl: &'static str,
    prefix: &'static str,
}

fn definition(key: &str) -> Option<ScheduleDefinition> {
    Some(match key {
        "node" => ScheduleDefinition {
            registry: "registry/nodejs.json",
            purl: "pkg:generic/nodejs",
            prefix: "nodejs.runtime.",
        },
        "python" => ScheduleDefinition {
            registry: "registry/python.json",
            purl: "pkg:generic/python",
            prefix: "python.runtime.",
        },
        "container-node" => ScheduleDefinition {
            registry: "registry/container.json",
            purl: "pkg:docker/library/node",
            prefix: "container.node.",
        },
        _ => return None,
    })
}

fn lifecycle_definition(runtime: &str) -> Option<ScheduleDefinition> {
    Some(match runtime {
        "nodejs" => ScheduleDefinition {
            registry: "registry/nodejs.json",
            purl: "pkg:generic/nodejs",
            prefix: "nodejs.runtime.",
        },
        "python" => ScheduleDefinition {
            registry: "registry/python.json",
            purl: "pkg:generic/python",
            prefix: "python.runtime.",
        },
        "go" => ScheduleDefinition {
            registry: "registry/go.json",
            purl: "pkg:generic/go",
            prefix: "go.runtime.",
        },
        "java" => ScheduleDefinition {
            registry: "registry/java.json",
            purl: "pkg:generic/java",
            prefix: "java.jdk.",
        },
        "dotnet" => ScheduleDefinition {
            registry: "registry/dotnet.json",
            purl: "pkg:generic/dotnet",
            prefix: "dotnet.runtime.",
        },
        "ruby" => ScheduleDefinition {
            registry: "registry/ruby.json",
            purl: "pkg:generic/ruby",
            prefix: "ruby.runtime.",
        },
        "php" => ScheduleDefinition {
            registry: "registry/php.json",
            purl: "pkg:generic/php",
            prefix: "php.runtime.",
        },
        "dart" => ScheduleDefinition {
            registry: "registry/dart.json",
            purl: "pkg:generic/dart",
            prefix: "dart.sdk.",
        },
        _ => return None,
    })
}

pub fn line_label(id: &str) -> CoreResult<String> {
    Ok(id.strip_suffix(".x").unwrap_or(id).to_owned())
}

fn rule_value(rule: &RegistryRule) -> CoreResult<Value> {
    let mut value =
        serde_json::to_value(rule).map_err(|error| JsError::error(error.to_string()))?;
    if let Some(provenance) = value.get_mut("provenance").and_then(Value::as_object_mut) {
        provenance.insert(
            "observedAt".to_owned(),
            Value::String("1970-01-01".to_owned()),
        );
    }
    Ok(value)
}

fn registry_rules(path: &str) -> CoreResult<Vec<(Value, RegistryRule)>> {
    let document = load_data_file(path)?;
    Ok(document
        .get("rules")
        .and_then(Value::as_array)
        .map(|rules| {
            rules
                .iter()
                .filter_map(|rule| {
                    let typed: RegistryRule = serde_json::from_value(rule.clone()).ok()?;
                    Some((rule.clone(), typed))
                })
                .collect()
        })
        .unwrap_or_default())
}

fn parse_rules(selected: Vec<Value>) -> CoreResult<Vec<Arc<Rule>>> {
    let mut rules = Vec::with_capacity(selected.len());
    for value in selected {
        let rule = Rule::from_value(&value).map_err(|error| JsError::error(error.message))?;
        rules.push(rule);
    }
    Ok(rules)
}

/// Release lines and Ebb's pick-version recommendation for a runtime on `asOf`.
pub fn runtime_schedule(key: &Value, as_of: &str) -> CoreResult<Value> {
    let key = key
        .as_str()
        .ok_or_else(|| JsError::type_error("runtime schedule key must be a string"))?;
    let definition = definition(key)
        .ok_or_else(|| JsError::error(format!("unknown runtime schedule key: {key}")))?;
    let mut selected = Vec::new();
    for (raw, typed) in registry_rules(definition.registry)? {
        if !typed.id.starts_with(definition.prefix) {
            continue;
        }
        if typed
            .release_date
            .as_deref()
            .is_some_and(|date| date > as_of)
        {
            continue;
        }
        selected.push(rule_value(&typed)?);
        let _ = raw;
    }
    let rules = parse_rules(selected)?;
    let result = supported_versions(
        definition.purl,
        &SupportedVersionsOptions {
            as_of: Some(as_of),
            rules: Some(&rules),
            lts_only: false,
        },
    )
    .map_err(|error| JsError::error(error.message))?;

    let mut lines = Vec::new();
    for line in result
        .get("lines")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let id = line.get("id").and_then(Value::as_str).unwrap_or("");
        let mut entry = Map::new();
        entry.insert("line".to_owned(), Value::String(line_label(id)?));
        entry.insert(
            "vers".to_owned(),
            line.get("vers").cloned().unwrap_or(Value::Null),
        );
        if let Some(start) = line.get("releaseDate").filter(|value| !value.is_null()) {
            entry.insert("start".to_owned(), start.clone());
        }
        if let Some(end) = line.get("endDate").filter(|value| !value.is_null()) {
            entry.insert("end".to_owned(), end.clone());
        }
        if line.get("lts").and_then(Value::as_bool) == Some(true) {
            entry.insert("lts".to_owned(), Value::Bool(true));
        }
        entry.insert(
            "status".to_owned(),
            line.get("status").cloned().unwrap_or(Value::Null),
        );
        entry.insert(
            "ruleId".to_owned(),
            line.get("ruleId").cloned().unwrap_or(Value::Null),
        );
        lines.push(Value::Object(entry));
    }
    let mut result_object = Map::new();
    result_object.insert("lines".to_owned(), Value::Array(lines));
    if let Some(line_id) = result
        .pointer("/recommendation/lineId")
        .and_then(Value::as_str)
    {
        result_object.insert(
            "recommended".to_owned(),
            Value::String(line_label(line_id)?),
        );
    }
    Ok(Value::Object(result_object))
}

pub fn line_supported(line: &Value, day: &str) -> CoreResult<bool> {
    let start_ok = match line.get("start").and_then(Value::as_str) {
        Some(start) => start <= day,
        None => true,
    };
    Ok(start_ok
        && line
            .get("end")
            .and_then(Value::as_str)
            .is_some_and(|end| day < end))
}

/// Whether the rule's line ends inside Ebb's built-in minimum horizon on `asOf`.
pub fn within_pick_horizon(runtime: &str, rule_id: &str, as_of: &str) -> CoreResult<Option<bool>> {
    let Some(definition) = lifecycle_definition(runtime) else {
        return Ok(None);
    };
    let mut selected = Vec::new();
    for (raw, typed) in registry_rules(definition.registry)? {
        if typed.id == rule_id {
            selected.push(rule_value(&typed)?);
        } else {
            let _ = raw;
        }
    }
    if selected.is_empty() {
        return Ok(None);
    }
    let rules = parse_rules(selected)?;
    let result = supported_versions(
        definition.purl,
        &SupportedVersionsOptions {
            as_of: Some(as_of),
            rules: Some(&rules),
            lts_only: false,
        },
    )
    .map_err(|error| JsError::error(error.message))?;
    let lines = result
        .get("lines")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    if lines == 0 {
        return Ok(None);
    }
    Ok(Some(
        result.get("recommendation").is_none_or(Value::is_null),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_strip_release_suffix() {
        assert_eq!(line_label("24.x").unwrap(), "24");
        assert_eq!(line_label("3.12").unwrap(), "3.12");
    }

    #[test]
    fn opt_in_replay_matches_the_baseline_node_schedule() {
        if crate::replay_data::embedded().unwrap().is_none() {
            return;
        }
        let schedule = runtime_schedule(&serde_json::json!("node"), "2026-01-01").unwrap();
        assert_eq!(schedule["recommended"], "24");
        assert!(
            schedule["lines"]
                .as_array()
                .unwrap()
                .iter()
                .any(|line| line["line"] == "22" && line["status"] == "ending")
        );
    }

    #[test]
    fn line_supported_checks_both_bounds() {
        let line = serde_json::json!({"start": "2024-01-01", "end": "2026-01-01"});
        assert!(line_supported(&line, "2025-01-01").unwrap());
        assert!(line_supported(&line, "2024-01-01").unwrap());
        assert!(line_supported(&serde_json::json!({"end": "2027-01-01"}), "2026-01-01").unwrap());
        assert!(!line_supported(&serde_json::json!({}), "2026-01-01").unwrap());
    }
}
