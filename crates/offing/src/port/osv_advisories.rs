//! Port of `src/osv-advisories.ts`.

use crate::port::ebb_data::load_data_file;
use crate::port::required::CoreResult;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub fn is_record(value: &Value) -> CoreResult<bool> {
    Ok(value.is_object())
}

/// Reads unfixed OSV advisory ids keyed by lifecycle rule id from the active data bundle.
pub fn advisory_ids_by_rule_id() -> CoreResult<Value> {
    let document = match load_data_file("registry/osv.json") {
        Ok(value) => value,
        Err(_) => return Ok(Value::Object(Map::new())),
    };
    if !document.is_object() {
        return Ok(Value::Object(Map::new()));
    }
    if velella_ebb::registry::validate_registry_v2(&document).is_err() {
        return Ok(Value::Object(Map::new()));
    }
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rule in document
        .get("rules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(extension) = rule.get("x-osv").and_then(Value::as_object) else {
            continue;
        };
        let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        let lifecycle_rule_id = extension
            .get("ruleId")
            .and_then(Value::as_str)
            .unwrap_or(rule_id);
        let mut ids: Vec<String> = extension
            .get("ids")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .map(str::to_owned)
            .collect();
        ids.sort();
        ids.dedup();
        if !ids.is_empty() {
            map.insert(lifecycle_rule_id.to_owned(), ids);
        }
    }
    let mut object = Map::new();
    for (key, ids) in map {
        object.insert(
            key,
            Value::Array(ids.into_iter().map(Value::String).collect()),
        );
    }
    Ok(Value::Object(object))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_rules_to_advisories() {
        let map = advisory_ids_by_rule_id().unwrap();
        let ids = map
            .get("npm.package.request.deprecated")
            .and_then(Value::as_array)
            .unwrap();
        assert!(ids.iter().any(|id| id == "GHSA-p8p7-x288-28g6"));
    }
}
