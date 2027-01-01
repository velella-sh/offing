//! Port of `src/detectors/npm/lockfiles/shared.ts`.

use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::package_support::js_ordered_keys;
use crate::port::required::{CoreResult, JsError};
use indexmap::{IndexMap, IndexSet};
use serde_json::Value;

pub type ResolvedVersions = IndexMap<String, IndexSet<String>>;
pub type DependencyGraph = IndexMap<String, IndexSet<String>>;

#[derive(Clone, Debug, Default)]
pub struct LockData {
    pub versions: ResolvedVersions,
    pub graph: DependencyGraph,
}

pub fn add_resolved(target: &mut ResolvedVersions, name: &str, version: &Value) {
    let Value::String(version) = version else {
        return;
    };
    if semver_shim::valid(version).is_none() {
        return;
    }
    target
        .entry(name.to_owned())
        .or_default()
        .insert(version.clone());
}

pub fn js_string_units(text: &str) -> Vec<String> {
    text.encode_utf16()
        .map(|unit| {
            char::from_u32(u32::from(unit))
                .map(|character| character.to_string())
                .unwrap_or_else(|| "\u{FFFD}".to_owned())
        })
        .collect()
}

pub fn js_object_entries(value: Option<&Value>) -> Vec<(String, Value)> {
    match value {
        Some(Value::Object(map)) => js_ordered_keys(map)
            .into_iter()
            .filter_map(|key| map.get(&key).map(|value| (key, value.clone())))
            .collect(),
        Some(Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(index, value)| (index.to_string(), value.clone()))
            .collect(),
        Some(Value::String(text)) => js_string_units(text)
            .into_iter()
            .enumerate()
            .map(|(index, character)| (index.to_string(), Value::String(character)))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn js_object_keys(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Object(map)) => js_ordered_keys(map),
        Some(Value::Array(items)) => (0..items.len()).map(|index| index.to_string()).collect(),
        Some(Value::String(text)) => (0..text.encode_utf16().count())
            .map(|index| index.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

pub fn add_edges(graph: &mut DependencyGraph, from: &str, sections: &[Option<&Value>]) {
    let edges = graph.entry(from.to_owned()).or_default();
    for section in sections {
        for name in js_object_keys(*section) {
            edges.insert(name);
        }
    }
}

pub fn empty_lock_data() -> LockData {
    LockData::default()
}

pub fn merge_lock_data(root: &LockData, own: &LockData) -> LockData {
    let mut versions = root.versions.clone();
    for (name, items) in &own.versions {
        let entry = versions.entry(name.clone()).or_default();
        for item in items {
            entry.insert(item.clone());
        }
    }
    let mut graph = root.graph.clone();
    for (name, edges) in &own.graph {
        let entry = graph.entry(name.clone()).or_default();
        for edge in edges {
            entry.insert(edge.clone());
        }
    }
    LockData { versions, graph }
}

pub fn lock_data_to_value(data: &LockData) -> Value {
    let versions: serde_json::Map<String, Value> = data
        .versions
        .iter()
        .map(|(name, versions)| {
            (
                name.clone(),
                Value::Array(
                    versions
                        .iter()
                        .map(|version| Value::String(version.clone()))
                        .collect(),
                ),
            )
        })
        .collect();
    let graph: serde_json::Map<String, Value> = data
        .graph
        .iter()
        .map(|(name, edges)| {
            (
                name.clone(),
                Value::Array(
                    edges
                        .iter()
                        .map(|edge| Value::String(edge.clone()))
                        .collect(),
                ),
            )
        })
        .collect();
    serde_json::json!({"versions": versions, "graph": graph})
}

pub fn lock_data_from_value(value: &Value) -> CoreResult<LockData> {
    let mut data = LockData::default();
    let Some(object) = value.as_object() else {
        return Err(JsError::type_error("lock data must be an object"));
    };
    for field in ["versions", "graph"] {
        let Some(entries) = object.get(field).and_then(Value::as_object) else {
            continue;
        };
        for (name, items) in entries {
            let Some(items) = items.as_array() else {
                continue;
            };
            for item in items {
                if let Some(text) = item.as_str() {
                    if field == "versions" {
                        data.versions
                            .entry(name.clone())
                            .or_default()
                            .insert(text.to_owned());
                    } else {
                        data.graph
                            .entry(name.clone())
                            .or_default()
                            .insert(text.to_owned());
                    }
                }
            }
        }
    }
    Ok(data)
}
