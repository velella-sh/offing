//! Port of `src/agent-hooks/json-edit.ts`.
//!
//! The baseline edits JSON text through YAML flow-collection source ranges so the user's formatting stays
//! untouched. This module scans JSON directly for the same key/value and item spans and applies the same
//! slices.

use crate::port::agent_instructions::agent_file_error;
use crate::port::offing_error::{PortResult, js_json_parse};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;

const ADDED_VERSION: &str = "\"version\" : 1";
const UNLOCATABLE: &str = "Could not locate the hooks in the JSON config, so it was not changed.";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookJson {
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrapped: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versioned: Option<bool>,
    pub entry: Map<String, Value>,
}

impl HookJson {
    pub fn new(event: impl Into<String>, entry: Map<String, Value>) -> Self {
        Self {
            event: event.into(),
            wrapped: None,
            versioned: None,
            entry,
        }
    }

    pub fn wrapped_false(&self) -> bool {
        self.wrapped == Some(false)
    }

    pub fn is_versioned(&self) -> bool {
        self.versioned == Some(true)
    }
}

#[derive(Clone, Debug)]
struct JsonNode {
    start: usize,
    end: usize,
    kind: JsonKind,
}

#[derive(Clone, Debug)]
enum JsonKind {
    Object(Vec<JsonPair>),
    Array(Vec<JsonNode>),
    Scalar,
}

#[derive(Clone, Debug)]
struct JsonPair {
    key: String,
    key_start: usize,
    value: JsonNode,
}

struct FieldRef<'a> {
    start: usize,
    end: usize,
    node: &'a JsonNode,
}

impl JsonNode {
    fn is_object(&self) -> bool {
        matches!(self.kind, JsonKind::Object(_))
    }

    fn is_array(&self) -> bool {
        matches!(self.kind, JsonKind::Array(_))
    }

    fn items(&self) -> Vec<(usize, usize)> {
        match &self.kind {
            JsonKind::Object(pairs) => pairs
                .iter()
                .map(|pair| (pair.key_start, pair.value.end))
                .collect(),
            JsonKind::Array(items) => items.iter().map(|node| (node.start, node.end)).collect(),
            JsonKind::Scalar => Vec::new(),
        }
    }

    fn field(&self, key: &str) -> Option<FieldRef<'_>> {
        let JsonKind::Object(pairs) = &self.kind else {
            return None;
        };
        let pair = pairs.iter().find(|pair| pair.key == key)?;
        Some(FieldRef {
            start: pair.key_start,
            end: pair.value.end,
            node: &pair.value,
        })
    }
}

struct JsonScanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonScanner<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn skip_whitespace(&mut self) {
        while matches!(
            self.bytes.get(self.pos).copied(),
            Some(b' ' | b'\t' | b'\n' | b'\r')
        ) {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self) -> Option<JsonNode> {
        self.skip_whitespace();
        let start = self.pos;
        match *self.bytes.get(self.pos)? {
            b'{' => self.parse_object(start),
            b'[' => self.parse_array(start),
            b'"' => {
                let end = self.scan_string(start)?;
                self.pos = end;
                Some(JsonNode {
                    start,
                    end,
                    kind: JsonKind::Scalar,
                })
            }
            b't' => self.literal(start, "true"),
            b'f' => self.literal(start, "false"),
            b'n' => self.literal(start, "null"),
            b'-' | b'0'..=b'9' => self.scan_number(start),
            _ => None,
        }
    }

    fn literal(&mut self, start: usize, word: &str) -> Option<JsonNode> {
        if self.bytes.get(start..start + word.len())? == word.as_bytes() {
            self.pos = start + word.len();
            Some(JsonNode {
                start,
                end: self.pos,
                kind: JsonKind::Scalar,
            })
        } else {
            None
        }
    }

    fn scan_number(&mut self, start: usize) -> Option<JsonNode> {
        let mut cursor = start;
        if self.bytes.get(cursor) == Some(&b'-') {
            cursor += 1;
        }
        while matches!(self.bytes.get(cursor).copied(), Some(b'0'..=b'9')) {
            cursor += 1;
        }
        if self.bytes.get(cursor) == Some(&b'.') {
            cursor += 1;
            while matches!(self.bytes.get(cursor).copied(), Some(b'0'..=b'9')) {
                cursor += 1;
            }
        }
        if matches!(self.bytes.get(cursor).copied(), Some(b'e' | b'E')) {
            cursor += 1;
            if matches!(self.bytes.get(cursor).copied(), Some(b'+' | b'-')) {
                cursor += 1;
            }
            while matches!(self.bytes.get(cursor).copied(), Some(b'0'..=b'9')) {
                cursor += 1;
            }
        }
        self.pos = cursor;
        Some(JsonNode {
            start,
            end: cursor,
            kind: JsonKind::Scalar,
        })
    }

    fn scan_string(&self, start: usize) -> Option<usize> {
        if self.bytes.get(start) != Some(&b'"') {
            return None;
        }
        let mut cursor = start + 1;
        while cursor < self.bytes.len() {
            match self.bytes[cursor] {
                b'"' => return Some(cursor + 1),
                b'\\' => {
                    cursor += 1;
                    match self.bytes.get(cursor).copied() {
                        Some(b'u') => {
                            if cursor + 4 >= self.bytes.len() {
                                return None;
                            }
                            cursor += 5;
                        }
                        Some(_) => cursor += 1,
                        None => return None,
                    }
                }
                _ => cursor += 1,
            }
        }
        None
    }

    fn parse_object(&mut self, start: usize) -> Option<JsonNode> {
        self.pos = start + 1;
        self.skip_whitespace();
        let mut pairs = Vec::new();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Some(JsonNode {
                start,
                end: self.pos,
                kind: JsonKind::Object(pairs),
            });
        }
        let mut seen = HashSet::new();
        loop {
            self.skip_whitespace();
            let key_start = self.pos;
            let key_end = self.scan_string(key_start)?;
            let key_text = std::str::from_utf8(self.bytes.get(key_start..key_end)?).ok()?;
            let key: String = serde_json::from_str(key_text).ok()?;
            if !seen.insert(key.clone()) {
                return None;
            }
            self.pos = key_end;
            self.skip_whitespace();
            if self.bytes.get(self.pos) != Some(&b':') {
                return None;
            }
            self.pos += 1;
            self.skip_whitespace();
            let value = self.parse_value()?;
            pairs.push(JsonPair {
                key,
                key_start,
                value,
            });
            self.skip_whitespace();
            match self.bytes.get(self.pos).copied() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Some(JsonNode {
                        start,
                        end: self.pos,
                        kind: JsonKind::Object(pairs),
                    });
                }
                _ => return None,
            }
        }
    }

    fn parse_array(&mut self, start: usize) -> Option<JsonNode> {
        self.pos = start + 1;
        self.skip_whitespace();
        let mut items = Vec::new();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Some(JsonNode {
                start,
                end: self.pos,
                kind: JsonKind::Array(items),
            });
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_whitespace();
            match self.bytes.get(self.pos).copied() {
                Some(b',') => {
                    self.pos += 1;
                    self.skip_whitespace();
                }
                Some(b']') => {
                    self.pos += 1;
                    return Some(JsonNode {
                        start,
                        end: self.pos,
                        kind: JsonKind::Array(items),
                    });
                }
                _ => return None,
            }
        }
    }
}

fn scan_json(text: &str) -> Option<JsonNode> {
    let mut scanner = JsonScanner::new(text);
    let node = scanner.parse_value()?;
    scanner.skip_whitespace();
    (scanner.pos == text.len()).then_some(node)
}

/// Use the source ranges of the JSON collection, after the caller validates the text as JSON.
fn tree(text: &str) -> PortResult<JsonNode> {
    if js_json_parse(text).is_err() {
        return Err(agent_file_error(UNLOCATABLE));
    }
    let root = scan_json(text).ok_or_else(|| agent_file_error(UNLOCATABLE))?;
    if !root.is_object() {
        return Err(agent_file_error(UNLOCATABLE));
    }
    Ok(root)
}

fn append(text: &str, parent: &JsonNode, fragment: &str) -> String {
    let items = parent.items();
    let last_end = items.last().map(|(_, end)| *end);
    let offset = last_end.unwrap_or(parent.start + 1);
    let mut output = String::with_capacity(text.len() + fragment.len() + 8);
    output.push_str(&text[..offset]);
    if last_end.is_some() {
        output.push(',');
    }
    output.push_str("\n  ");
    output.push_str(fragment);
    output.push_str(&text[offset..]);
    output
}

fn omit(text: &str, parent: &JsonNode, item_start: usize, item_end: usize) -> String {
    let siblings = parent.items();
    let index = siblings.iter().position(|(start, _)| *start == item_start);
    let previous = index.and_then(|index| index.checked_sub(1).map(|before| siblings[before]));
    let next = index.and_then(|index| siblings.get(index + 1).copied());
    if let Some((_, previous_end)) = previous {
        return format!("{}{}", &text[..previous_end], &text[item_end..]);
    }
    if let Some((next_start, _)) = next {
        return format!("{}{}", &text[..item_start], &text[next_start..]);
    }
    let opening = parent.start + 1;
    let start = if opening <= item_start && &text[opening..item_start] == "\n  " {
        opening
    } else {
        item_start
    };
    format!("{}{}", &text[..start], &text[item_end..])
}

fn json_string(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

fn property(key: &str, value: &Value) -> String {
    format!(
        "{}: {}",
        json_string(&Value::String(key.to_string())),
        json_string(value)
    )
}

fn event_value(spec: &HookJson) -> Value {
    let mut object = Map::new();
    object.insert(
        spec.event.clone(),
        Value::Array(vec![Value::Object(spec.entry.clone())]),
    );
    Value::Object(object)
}

fn event_collection<'a>(root: &'a JsonNode, spec: &HookJson) -> Option<&'a JsonNode> {
    if spec.wrapped_false() {
        return Some(root);
    }
    let node = root.field("hooks")?.node;
    node.is_object().then_some(node)
}

fn insert_entry(text: &str, spec: &HookJson) -> PortResult<String> {
    let root = tree(text)?;
    let config = event_collection(&root, spec);
    let list = config
        .and_then(|config| config.field(&spec.event))
        .map(|field| field.node);
    if let Some(list) = list
        && list.is_array()
    {
        return Ok(append(
            text,
            list,
            &json_string(&Value::Object(spec.entry.clone())),
        ));
    }
    if let Some(config) = config {
        let value = property(
            &spec.event,
            &Value::Array(vec![Value::Object(spec.entry.clone())]),
        );
        return Ok(append(text, config, &value));
    }
    let value = property("hooks", &event_value(spec));
    Ok(append(text, &root, &value))
}

pub fn insert_hook(text: &str, spec: &HookJson) -> PortResult<String> {
    let updated = insert_entry(text, spec)?;
    if !spec.is_versioned() {
        return Ok(updated);
    }
    let root = tree(&updated)?;
    if root.field("version").is_some() {
        return Ok(updated);
    }
    Ok(append(&updated, &root, ADDED_VERSION))
}

pub(crate) fn json_deep_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(left), Value::Bool(right)) => left == right,
        (Value::Number(left), Value::Number(right)) => match (left.as_f64(), right.as_f64()) {
            (Some(left), Some(right)) => left == right,
            _ => left == right,
        },
        (Value::String(left), Value::String(right)) => left == right,
        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right.iter())
                    .all(|(left, right)| json_deep_equal(left, right))
        }
        (Value::Object(left), Value::Object(right)) => {
            left.len() == right.len()
                && left.iter().all(|(key, value)| {
                    right
                        .get(key)
                        .is_some_and(|other| json_deep_equal(value, other))
                })
        }
        _ => false,
    }
}

fn number_matches(source: &str, target: &Value) -> bool {
    let Value::Number(number) = target else {
        return false;
    };
    let Some(expected) = number.as_f64() else {
        return false;
    };
    let Ok(actual) = source.parse::<f64>() else {
        return false;
    };
    if actual == 0.0 && expected == 0.0 {
        actual.is_sign_negative() == expected.is_sign_negative()
    } else {
        actual == expected
    }
}

fn node_matches_value(text: &str, node: &JsonNode, target: &Value) -> bool {
    match (&node.kind, target) {
        (JsonKind::Object(pairs), Value::Object(values)) => {
            pairs.len() == values.len()
                && pairs.iter().all(|pair| {
                    values
                        .get(&pair.key)
                        .is_some_and(|value| node_matches_value(text, &pair.value, value))
                })
        }
        (JsonKind::Array(items), Value::Array(values)) => {
            items.len() == values.len()
                && items
                    .iter()
                    .zip(values)
                    .all(|(item, value)| node_matches_value(text, item, value))
        }
        (JsonKind::Scalar, Value::Null) => &text[node.start..node.end] == "null",
        (JsonKind::Scalar, Value::Bool(value)) => {
            &text[node.start..node.end] == if *value { "true" } else { "false" }
        }
        (JsonKind::Scalar, Value::String(value)) => {
            matches!(js_json_parse(&text[node.start..node.end]), Ok(Value::String(parsed)) if parsed == *value)
        }
        (JsonKind::Scalar, Value::Number(_)) => number_matches(&text[node.start..node.end], target),
        _ => false,
    }
}

fn source_matches_value(text: &str, start: usize, end: usize, target: &Value) -> bool {
    let source = &text[start..end];
    let Some(node) = scan_json(source) else {
        return false;
    };
    node_matches_value(source, &node, target)
}

fn matches(text: &str, start: usize, end: usize, entry: &Map<String, Value>) -> bool {
    let target = Value::Object(entry.clone());
    if source_matches_value(text, start, end, &target) {
        return true;
    }
    let serialized = json_string(&target).replacen(
        "\"command\":\"offing hook ",
        "\"command\":\"npx --no-install offing hook ",
        1,
    );
    let Ok(legacy) = js_json_parse(&serialized) else {
        return false;
    };
    source_matches_value(text, start, end, &legacy)
}

fn remove_entry(text: &str, spec: &HookJson) -> PortResult<String> {
    let root = tree(text)?;
    let Some(config) = event_collection(&root, spec) else {
        return Ok(text.to_string());
    };
    let Some(event) = config.field(&spec.event) else {
        return Ok(text.to_string());
    };
    if !event.node.is_array() {
        return Ok(text.to_string());
    }
    let wrapper = root.field("hooks");
    if !spec.wrapped_false()
        && let Some(wrapper) = wrapper
        && text[wrapper.start..wrapper.end] == property("hooks", &event_value(spec))
    {
        return Ok(omit(text, &root, wrapper.start, wrapper.end));
    }
    let expected_event = property(
        &spec.event,
        &Value::Array(vec![Value::Object(spec.entry.clone())]),
    );
    if text[event.start..event.end] == expected_event {
        return Ok(omit(text, config, event.start, event.end));
    }
    if let Some((start, end)) = event
        .node
        .items()
        .into_iter()
        .find(|(start, end)| matches(text, *start, *end, &spec.entry))
    {
        return Ok(omit(text, event.node, start, end));
    }
    Ok(text.to_string())
}

pub fn remove_hook(text: &str, spec: &HookJson) -> PortResult<String> {
    let updated = remove_entry(text, spec)?;
    if updated == text || !spec.is_versioned() {
        return Ok(updated);
    }
    let root = tree(&updated)?;
    if let Some(version) = root.field("version")
        && &updated[version.start..version.end] == ADDED_VERSION
    {
        return Ok(omit(&updated, &root, version.start, version.end));
    }
    Ok(updated)
}
