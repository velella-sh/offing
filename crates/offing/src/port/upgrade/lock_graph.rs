//! Port of `src/upgrade/lock-graph.ts`.

use crate::port::detectors::npm::dependency_graph::sort_js;
use crate::port::detectors::package_support::{js_array_index, js_ordered_keys};
use crate::port::required::{CoreResult, JsError};
use serde_json::{Map, Value};

pub fn is_record(value: &Value) -> CoreResult<bool> {
    Ok(value.is_object())
}

pub fn object(value: &Value) -> CoreResult<Value> {
    Ok(if value.is_object() {
        value.clone()
    } else {
        Value::Object(Map::new())
    })
}

pub fn list(value: &Value) -> CoreResult<Vec<Value>> {
    Ok(value.as_array().cloned().unwrap_or_default())
}

fn strings_of(value: Option<&Value>) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    match value {
        Value::Array(items) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Value::Object(map) => js_ordered_keys(map),
        _ => Vec::new(),
    }
}

fn graph_edges(value: &Value) -> Vec<(String, Vec<String>)> {
    let Some(edges) = value.get("edges") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(map) = edges.as_object() {
        for name in js_ordered_keys(map) {
            let neighbours = map.get(&name).unwrap_or(&Value::Null);
            out.push((name, strings_of(Some(neighbours))));
        }
    } else if let Some(items) = edges.as_array() {
        for (index, item) in items.iter().enumerate() {
            let neighbours = match item {
                Value::String(text) => text.chars().map(|c| c.to_string()).collect(),
                other => strings_of(Some(other)),
            };
            out.push((index.to_string(), neighbours));
        }
    }
    out
}

/// BFS shortest chain, visiting neighbours in name order.
pub fn shortest_path(
    edges: &[(String, Vec<String>)],
    direct: &[String],
    target: &str,
) -> Option<Vec<String>> {
    let mut parents: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    let mut frontier: Vec<String> = direct.to_vec();
    sort_js(&mut frontier);
    for name in &frontier {
        parents.insert(name.clone(), None);
    }
    while !frontier.is_empty() && !parents.contains_key(target) {
        let mut next = Vec::new();
        for name in &frontier {
            let mut neighbours = edges
                .iter()
                .find(|(edge_name, _)| edge_name == name)
                .map(|(_, values)| values.clone())
                .unwrap_or_default();
            sort_js(&mut neighbours);
            for dependency in neighbours {
                if parents.contains_key(&dependency) {
                    continue;
                }
                parents.insert(dependency.clone(), Some(name.clone()));
                next.push(dependency);
            }
        }
        frontier = next;
    }
    if !parents.contains_key(target) {
        return None;
    }
    let mut path = Vec::new();
    let mut current = Some(target.to_owned());
    while let Some(name) = current {
        let parent = parents.get(&name).cloned().flatten();
        path.push(name);
        current = parent;
    }
    path.reverse();
    Some(path)
}

fn label_value(labels: Option<&Value>, node: &str) -> Option<Value> {
    let labels = labels?;
    match labels {
        Value::Object(map) => map.get(node).cloned(),
        Value::Array(items) => js_array_index(node)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| items.get(index).cloned()),
        _ => None,
    }
}

pub fn locked_chain(graph: &Value, id: &str) -> CoreResult<Option<Vec<Value>>> {
    let edges = graph_edges(graph);
    let roots: Vec<String> = graph
        .get("roots")
        .map(|value| strings_of(Some(value)))
        .unwrap_or_default();
    let Some(chain) = shortest_path(&edges, &roots, id) else {
        return Ok(None);
    };
    let labels = graph.get("labels");
    Ok(Some(
        chain
            .into_iter()
            .map(|node| match label_value(labels, &node) {
                Some(Value::Null) | None => Value::String(node),
                Some(value) => value,
            })
            .collect(),
    ))
}

fn section_value(entry: &Value, name: &str) -> CoreResult<Option<Value>> {
    match entry {
        Value::Null => Err(JsError::type_error(format!(
            "Cannot read properties of null (reading '{name}')"
        ))),
        Value::Object(map) => Ok(map.get(name).cloned()),
        Value::Array(items) => Ok(js_array_index(name)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| items.get(index).cloned())),
        Value::String(_) | Value::Number(_) | Value::Bool(_) => Ok(None),
    }
}

pub fn sections(entry: &Value, names: &[String]) -> CoreResult<Vec<String>> {
    let mut result = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for name in names {
        let section = section_value(entry, name)?;
        for key in section
            .as_ref()
            .and_then(Value::as_object)
            .map(js_ordered_keys)
            .unwrap_or_default()
        {
            if seen.insert(key.clone()) {
                result.push(key);
            }
        }
    }
    Ok(result)
}
