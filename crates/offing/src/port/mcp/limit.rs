//! Port of `src/mcp/limit.ts`.

use crate::port::offing_error::{PortError, PortResult, js_number_to_string, js_trim_end};
use serde_json::{Map, Number, Value};

pub const MAX_TOOL_TOKENS: f64 = 2000.0;
const CHARS_PER_TOKEN: f64 = 3.0;
const LONG_STRING_CHARS: f64 = 600.0;
const MIN_STRING_CHARS: f64 = 24.0;
const SMALL_LIST_SHARE: f64 = 0.25;
pub const TRUNCATION_MARKER: &str = " …[truncated]";
const PROTECTED_KEYS: [&str; 2] = ["status", "replacement"];

fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn utf16_text(units: &[u16]) -> String {
    // JS strings may hold a lone UTF-16 surrogate after a cut. Rust strings cannot, so keep it in a
    // private-use slot that `escape_string` writes back as the same `\udxxx` JSON escape.
    let mut output = String::new();
    let mut index = 0usize;
    while index < units.len() {
        let unit = units[index];
        if (0xD800..=0xDBFF).contains(&unit)
            && let Some(&low) = units.get(index + 1)
            && (0xDC00..=0xDFFF).contains(&low)
        {
            let combined = 0x10000 + ((u32::from(unit) - 0xD800) << 10) + (u32::from(low) - 0xDC00);
            output.push(char::from_u32(combined).unwrap_or('\u{FFFD}'));
            index += 2;
            continue;
        }
        if (0xD800..=0xDFFF).contains(&unit) {
            let slot = 0xE000 + (u32::from(unit) - 0xD800);
            if let Some(character) = char::from_u32(slot) {
                output.push(character);
            }
        } else if let Some(character) = char::from_u32(u32::from(unit)) {
            output.push(character);
        }
        index += 1;
    }
    output
}

pub fn estimate_tokens(text: &str) -> f64 {
    (js_len(text) as f64 / CHARS_PER_TOKEN).ceil()
}

fn escape_string(text: &str) -> String {
    let mut output = String::with_capacity(text.len() + 2);
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character if ('\u{E000}'..='\u{E7FF}').contains(&character) => {
                let unit = 0xD800 + (character as u32 - 0xE000);
                output.push_str(&format!("\\u{unit:04x}"));
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn number_text(number: &Number) -> String {
    number
        .as_f64()
        .map(js_number_to_string)
        .unwrap_or_else(|| number.to_string())
}

fn write_value(value: &Value, depth: usize, pretty: bool, output: &mut String) {
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
        Value::Number(number) => output.push_str(&number_text(number)),
        Value::String(text) => output.push_str(&escape_string(text)),
        Value::Array(items) => {
            if items.is_empty() {
                output.push_str("[]");
                return;
            }
            output.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                if pretty {
                    output.push('\n');
                    output.push_str(&"  ".repeat(depth + 1));
                }
                write_value(item, depth + 1, pretty, output);
            }
            if pretty {
                output.push('\n');
                output.push_str(&"  ".repeat(depth));
            }
            output.push(']');
        }
        Value::Object(object) => {
            if object.is_empty() {
                output.push_str("{}");
                return;
            }
            output.push('{');
            for (index, (key, item)) in object.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                if pretty {
                    output.push('\n');
                    output.push_str(&"  ".repeat(depth + 1));
                }
                output.push_str(&escape_string(key));
                output.push(':');
                if pretty {
                    output.push(' ');
                }
                write_value(item, depth + 1, pretty, output);
            }
            if pretty {
                output.push('\n');
                output.push_str(&"  ".repeat(depth));
            }
            output.push('}');
        }
    }
}

pub fn serialized(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, 0, true, &mut output);
    output
}

fn serialized_compact(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, 0, false, &mut output);
    output
}

pub fn clip_text(text: &str, limit: f64) -> String {
    let base = text.strip_suffix(TRUNCATION_MARKER).unwrap_or(text);
    let base_units: Vec<u16> = base.encode_utf16().collect();
    let base_length = base_units.len() as f64;
    if base_length <= limit {
        return text.to_string();
    }
    let end = if limit.is_nan() {
        0
    } else if limit < 0.0 {
        let start = (base_units.len() as i64).saturating_add(limit.trunc() as i64);
        start.max(0) as usize
    } else if limit >= base_length {
        base_units.len()
    } else {
        limit.trunc() as usize
    };
    let head_units = &base_units[..end];
    let head = utf16_text(head_units);
    let head_units_str: Vec<u16> = head.encode_utf16().collect();
    let newline = head_units_str
        .iter()
        .rposition(|unit| *unit == u16::from(b'\n'));
    let space = head_units_str
        .iter()
        .rposition(|unit| *unit == u16::from(b' '));
    let break_at: i64 = match (newline, space) {
        (Some(position), _) => position as i64,
        (None, Some(position)) => position as i64,
        (None, None) => -1,
    };
    let sliced = if (break_at as f64) > limit / 2.0 {
        utf16_text(&head_units_str[..break_at.max(0) as usize])
    } else {
        head
    };
    format!("{}{}", js_trim_end(&sliced), TRUNCATION_MARKER)
}

pub fn is_object(value: &Value) -> bool {
    value.is_object()
}

pub fn is_list(value: &Value) -> bool {
    value.is_array()
}

fn clipped_add(clipped: &mut Vec<String>, path: &str) {
    if !clipped.iter().any(|entry| entry == path) {
        clipped.push(path.to_string());
    }
}

fn uri_error() -> PortError {
    PortError {
        name: "URIError".into(),
        message: "URI malformed".into(),
        code: None,
    }
}

fn decode_uri_component(text: &str) -> PortResult<String> {
    let mut bytes = Vec::new();
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character == '%' {
            let high = characters.next();
            let low = characters.next();
            let hex = |value: Option<char>| -> Option<u8> {
                let value = value?;
                if !value.is_ascii_hexdigit() {
                    return None;
                }
                value.to_digit(16).map(|digit| digit as u8)
            };
            let (Some(high), Some(low)) = (hex(high), hex(low)) else {
                return Err(uri_error());
            };
            bytes.push(high * 16 + low);
        } else {
            let mut buffer = [0u8; 4];
            bytes.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
        }
    }
    String::from_utf8(bytes).map_err(|_| uri_error())
}

fn canonical_index(key: &str) -> Option<usize> {
    let bytes = key.as_bytes();
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    if bytes.len() > 1 && bytes[0] == b'0' {
        return None;
    }
    let value: u64 = key.parse().ok()?;
    if value > 4_294_967_294 {
        return None;
    }
    usize::try_from(value).ok()
}

/// The node a JSON Pointer names, following JavaScript property lookup on JSON values.
pub fn resolve_pointer(document: &Value, pointer: &str) -> PortResult<Option<Value>> {
    let mut node = document.clone();
    for part in pointer.split('/').filter(|part| !part.is_empty()) {
        let decoded = decode_uri_component(part)?;
        let key = decoded.replace("~1", "/").replace("~0", "~");
        let next = match &node {
            Value::Object(object) => object.get(&key).cloned(),
            Value::Array(items) => {
                if key == "length" {
                    Some(Value::Number(Number::from(items.len())))
                } else {
                    canonical_index(&key).and_then(|index| items.get(index).cloned())
                }
            }
            Value::String(text) => {
                if key == "length" {
                    Some(Value::Number(Number::from(text.encode_utf16().count())))
                } else if let Some(index) = canonical_index(&key) {
                    let units: Vec<u16> = text.encode_utf16().collect();
                    units
                        .get(index)
                        .map(|unit| Value::String(String::from_utf16_lossy(&[*unit])))
                } else {
                    None
                }
            }
            _ => None,
        };
        match next {
            Some(value) => node = value,
            None => return Ok(None),
        }
    }
    Ok(Some(node))
}

/// The deferred `resolvePointer` seam from `src/mcp/output-schema.ts`.
pub trait OutputSchemaBoundary {
    fn resolve_pointer(&self, document: &Value, pointer: &str) -> PortResult<Option<Value>>;
}

pub struct JsPointerResolver;

impl OutputSchemaBoundary for JsPointerResolver {
    fn resolve_pointer(&self, document: &Value, pointer: &str) -> PortResult<Option<Value>> {
        resolve_pointer(document, pointer)
    }
}

fn local_schema(
    boundary: &dyn OutputSchemaBoundary,
    schema: Option<&Value>,
    document: &Value,
) -> PortResult<Option<Value>> {
    let Some(schema) = schema else {
        return Ok(None);
    };
    let Some(object) = schema.as_object() else {
        return Ok(Some(schema.clone()));
    };
    let Some(reference) = object.get("$ref").and_then(Value::as_str) else {
        return Ok(Some(schema.clone()));
    };
    if !reference.starts_with("#/") {
        return Ok(Some(schema.clone()));
    }
    let target = boundary.resolve_pointer(document, &reference[1..])?;
    let Some(Value::Object(target)) = target else {
        return Ok(Some(schema.clone()));
    };
    let mut result = target;
    for (key, value) in object {
        if key != "$ref" {
            result.insert(key.clone(), value.clone());
        }
    }
    Ok(Some(Value::Object(result)))
}

fn severity_levels(element_schema: Option<&Value>) -> Vec<Value> {
    let properties = element_schema
        .and_then(Value::as_object)
        .and_then(|object| object.get("properties"))
        .and_then(Value::as_object);
    let severity = properties
        .and_then(|properties| properties.get("severity"))
        .and_then(Value::as_object);
    severity
        .and_then(|severity| severity.get("enum"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn ranking_of(arena: &Arena, original: &[usize], element_schema: Option<&Value>) -> Vec<usize> {
    let levels = severity_levels(element_schema);
    let rank = |id: usize| -> i64 {
        let Some(Node::Object(pairs)) = arena.nodes.get(id) else {
            return -1;
        };
        let Some(value_id) = pairs
            .iter()
            .find(|(key, _)| key == "severity")
            .map(|(_, value)| *value)
        else {
            return -1;
        };
        let value = arena.to_value_at(value_id);
        let mut found = -1i64;
        for (index, level) in levels.iter().enumerate() {
            if *level == value {
                found = index as i64;
            }
        }
        found
    };
    let mut indices: Vec<usize> = (0..original.len()).collect();
    indices.sort_by(|left, right| {
        rank(original[*right])
            .cmp(&rank(original[*left]))
            .then_with(|| left.cmp(right))
    });
    indices
}

#[derive(Clone)]
enum Node {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<usize>),
    Object(Vec<(String, usize)>),
}

struct Arena {
    nodes: Vec<Node>,
}

impl Arena {
    fn new(value: &Value) -> (Self, usize) {
        let mut arena = Arena { nodes: Vec::new() };
        let root = arena.add(value);
        (arena, root)
    }

    fn add(&mut self, value: &Value) -> usize {
        let node = match value {
            Value::Null => Node::Null,
            Value::Bool(value) => Node::Bool(*value),
            Value::Number(number) => Node::Number(number.clone()),
            Value::String(text) => Node::String(text.clone()),
            Value::Array(items) => {
                let children: Vec<usize> = items.iter().map(|item| self.add(item)).collect();
                Node::Array(children)
            }
            Value::Object(object) => {
                let mut pairs = Vec::new();
                let entries: Vec<(String, Value)> = object
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect();
                for (key, value) in entries {
                    let child = self.add(&value);
                    pairs.push((key, child));
                }
                Node::Object(pairs)
            }
        };
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    fn to_value_at(&self, id: usize) -> Value {
        match &self.nodes[id] {
            Node::Null => Value::Null,
            Node::Bool(value) => Value::Bool(*value),
            Node::Number(number) => Value::Number(number.clone()),
            Node::String(text) => Value::String(text.clone()),
            Node::Array(items) => {
                Value::Array(items.iter().map(|item| self.to_value_at(*item)).collect())
            }
            Node::Object(pairs) => {
                let mut object = Map::new();
                for (key, value) in pairs {
                    object.insert(key.clone(), self.to_value_at(*value));
                }
                Value::Object(object)
            }
        }
    }

    fn serialized_compact_at(&self, id: usize) -> String {
        serialized_compact(&self.to_value_at(id))
    }

    fn set_root_property(&mut self, root: usize, key: &str, value: Value) {
        let value_id = self.add(&value);
        if let Node::Object(pairs) = &mut self.nodes[root] {
            if let Some((_, existing)) = pairs.iter_mut().find(|(name, _)| name == key) {
                *existing = value_id;
            } else {
                pairs.push((key.to_string(), value_id));
            }
        }
    }
}

fn clip_strings(arena: &mut Arena, id: usize, limit: f64, path: &str, clipped: &mut Vec<String>) {
    match arena.nodes[id].clone() {
        Node::Array(children) => {
            let at = format!("{path}[]");
            for child in children {
                if let Node::String(text) = arena.nodes[child].clone() {
                    if (js_len(&text) as f64) > limit {
                        arena.nodes[child] = Node::String(clip_text(&text, limit));
                        clipped_add(clipped, &at);
                    }
                } else {
                    clip_strings(arena, child, limit, &at, clipped);
                }
            }
        }
        Node::Object(pairs) => {
            for (key, value) in pairs {
                let at = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                if let Node::String(text) = arena.nodes[value].clone() {
                    if (js_len(&text) as f64) > limit && !PROTECTED_KEYS.contains(&key.as_str()) {
                        arena.nodes[value] = Node::String(clip_text(&text, limit));
                        clipped_add(clipped, &at);
                    }
                } else {
                    clip_strings(arena, value, limit, &at, clipped);
                }
            }
        }
        _ => {}
    }
}

#[derive(Clone)]
struct Slot {
    node: usize,
    original: Vec<usize>,
    size: f64,
    ranking: Vec<usize>,
    kept: Vec<bool>,
    minimum: usize,
    pattern: String,
    parent: Option<usize>,
    parent_index: usize,
}

impl Slot {
    fn kept_count(&self) -> usize {
        self.kept.iter().filter(|kept| **kept).count()
    }
}

struct SlotWalker<'a> {
    arena: &'a Arena,
    document: &'a Value,
    boundary: &'a dyn OutputSchemaBoundary,
    slots: Vec<Slot>,
}

impl SlotWalker<'_> {
    fn visit(
        &mut self,
        node: usize,
        at: Option<&Value>,
        path: &str,
        above: Option<usize>,
        index: usize,
    ) -> PortResult<()> {
        let Some(resolved) = local_schema(self.boundary, at, self.document)? else {
            return Ok(());
        };
        let Some(resolved_object) = resolved.as_object() else {
            return Ok(());
        };
        enum Shape {
            Array(Vec<usize>),
            Object(Vec<(String, usize)>),
            Other,
        }
        let shape = match &self.arena.nodes[node] {
            Node::Array(children) => Shape::Array(children.clone()),
            Node::Object(pairs) => Shape::Object(pairs.clone()),
            _ => Shape::Other,
        };
        match shape {
            Shape::Array(children) => {
                if resolved_object.get("type").and_then(Value::as_str) != Some("array") {
                    return Ok(());
                }
                let original = children;
                let ranking = ranking_of(self.arena, &original, resolved_object.get("items"));
                let size = estimate_tokens(&self.arena.serialized_compact_at(node));
                let minimum = resolved_object
                    .get("minItems")
                    .and_then(Value::as_f64)
                    .map(|value| value.max(0.0).trunc() as usize)
                    .unwrap_or(0);
                let slot = Slot {
                    node,
                    original: original.clone(),
                    size,
                    ranking,
                    kept: vec![true; original.len()],
                    minimum,
                    pattern: path.to_string(),
                    parent: above,
                    parent_index: index,
                };
                let slot_index = self.slots.len();
                self.slots.push(slot);
                let items_schema = resolved_object.get("items").cloned();
                let child_path = format!("{path}[]");
                for (position, child) in original.iter().enumerate() {
                    self.visit(
                        *child,
                        items_schema.as_ref(),
                        &child_path,
                        Some(slot_index),
                        position,
                    )?;
                }
            }
            Shape::Object(pairs) => {
                let properties = resolved_object.get("properties").and_then(Value::as_object);
                for (key, value) in pairs {
                    let child_at = properties.and_then(|properties| properties.get(&key));
                    let child_path = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    self.visit(value, child_at, &child_path, above, index)?;
                }
            }
            Shape::Other => {}
        }
        Ok(())
    }
}

fn collect_slots(
    arena: &Arena,
    document: &Value,
    node: usize,
    boundary: &dyn OutputSchemaBoundary,
) -> PortResult<Vec<Slot>> {
    let mut walker = SlotWalker {
        arena,
        document,
        boundary,
        slots: Vec::new(),
    };
    walker.visit(node, Some(document), "", None, 0)?;
    Ok(walker.slots)
}

fn sync(arena: &mut Arena, slot: &Slot) {
    let mut children = Vec::new();
    for (index, id) in slot.original.iter().enumerate() {
        if slot.kept.get(index).copied().unwrap_or(false) {
            children.push(*id);
        }
    }
    arena.nodes[slot.node] = Node::Array(children);
}

fn visible(slots: &[Slot], slot_index: usize) -> bool {
    let mut current = slot_index;
    while let Some(parent) = slots[current].parent {
        let parent_index = slots[current].parent_index;
        if !slots[parent]
            .kept
            .get(parent_index)
            .copied()
            .unwrap_or(false)
        {
            return false;
        }
        current = parent;
    }
    true
}

fn inside_element(slots: &[Slot], candidate: usize, list: usize, index: usize) -> bool {
    let mut current = candidate;
    while let Some(parent) = slots[current].parent {
        if parent == list && slots[current].parent_index == index {
            return true;
        }
        current = parent;
    }
    false
}

fn has_ancestor(slots: &[Slot], slot: usize, ancestor: usize) -> bool {
    let mut current = slot;
    while let Some(parent) = slots[current].parent {
        if parent == ancestor {
            return true;
        }
        current = parent;
    }
    false
}

fn fewest(slot: &Slot) -> Vec<bool> {
    let mut kept = vec![false; slot.original.len()];
    for index in slot.ranking.iter().take(slot.minimum) {
        if let Some(flag) = kept.get_mut(*index) {
            *flag = true;
        }
    }
    kept
}

fn nested_keep(slot: &Slot, whole: bool) -> Vec<bool> {
    if whole {
        vec![true; slot.original.len()]
    } else {
        fewest(slot)
    }
}

fn floor(state: &mut State, slot_index: usize) {
    for nested in 0..state.slots.len() {
        if nested == slot_index || has_ancestor(&state.slots, nested, slot_index) {
            let kept = fewest(&state.slots[nested]);
            state.slots[nested].kept = kept;
        }
    }
    for nested in 0..state.slots.len() {
        let slot = state.slots[nested].clone();
        sync(&mut state.arena, &slot);
    }
}

fn restore_element(state: &mut State, list: usize, index: usize, whole: bool) {
    if let Some(flag) = state.slots[list].kept.get_mut(index) {
        *flag = true;
    }
    let nested_indices: Vec<usize> = (0..state.slots.len())
        .filter(|nested| inside_element(&state.slots, *nested, list, index))
        .collect();
    for nested in nested_indices {
        let kept = nested_keep(&state.slots[nested], whole);
        state.slots[nested].kept = kept;
        let slot = state.slots[nested].clone();
        sync(&mut state.arena, &slot);
    }
    let slot = state.slots[list].clone();
    sync(&mut state.arena, &slot);
}

fn next_element(slot: &Slot) -> Option<usize> {
    slot.ranking
        .iter()
        .copied()
        .find(|index| !slot.kept.get(*index).copied().unwrap_or(false))
}

fn priority(arena: &Arena, slot: &Slot) -> u8 {
    let objects = slot
        .original
        .first()
        .and_then(|id| arena.nodes.get(*id))
        .is_some_and(|node| matches!(node, Node::Object(_) | Node::Array(_)));
    if slot.size <= MAX_TOOL_TOKENS * SMALL_LIST_SHARE {
        0
    } else if objects {
        1
    } else {
        2
    }
}

struct State {
    arena: Arena,
    root: usize,
    slots: Vec<Slot>,
    hint: String,
    clipped: Vec<String>,
}

fn omissions(slots: &[Slot]) -> Vec<Value> {
    let mut totals: Vec<(String, usize, usize)> = Vec::new();
    for (index, slot) in slots.iter().enumerate() {
        let entry = match totals.iter_mut().find(|(pat, _, _)| *pat == slot.pattern) {
            Some(entry) => entry,
            None => {
                totals.push((slot.pattern.clone(), 0, 0));
                totals.last_mut().unwrap()
            }
        };
        entry.2 += slot.original.len();
        if visible(slots, index) {
            entry.1 += slot.kept_count();
        }
    }
    totals
        .into_iter()
        .filter(|(_, shown, total)| shown < total)
        .map(|(path, shown, total)| {
            let mut object = Map::new();
            object.insert("path".into(), Value::String(path));
            object.insert("shown".into(), Value::Number(Number::from(shown)));
            object.insert("total".into(), Value::Number(Number::from(total)));
            Value::Object(object)
        })
        .collect()
}

fn write_more(state: &mut State, estimated_tokens: f64) {
    let mut more = Map::new();
    more.insert("truncated".into(), Value::Bool(true));
    more.insert("hint".into(), Value::String(state.hint.clone()));
    more.insert("omitted".into(), Value::Array(omissions(&state.slots)));
    if !state.clipped.is_empty() {
        more.insert(
            "clipped".into(),
            Value::Array(
                state
                    .clipped
                    .iter()
                    .map(|path| Value::String(path.clone()))
                    .collect(),
            ),
        );
    }
    more.insert(
        "estimatedTokens".into(),
        Value::Number(Number::from(estimated_tokens as i64)),
    );
    state
        .arena
        .set_root_property(state.root, "more", Value::Object(more));
}

fn fits(state: &mut State) -> bool {
    write_more(state, 9999.0);
    estimate_tokens(&serialized(&state.arena.to_value_at(state.root))) <= MAX_TOOL_TOKENS
}

fn measure(state: &mut State) {
    let mut tokens = 9999.0;
    for _ in 0..3 {
        let measured = estimate_tokens(&serialized(&state.arena.to_value_at(state.root)));
        if measured == tokens {
            return;
        }
        tokens = measured;
        write_more(state, measured);
    }
}

fn keep_first_elements(state: &mut State) {
    for slot_index in 0..state.slots.len() {
        let Some(first) = state.slots[slot_index].ranking.first().copied() else {
            continue;
        };
        if !visible(&state.slots, slot_index) {
            continue;
        }
        restore_element(state, slot_index, first, false);
        if !fits(state) {
            floor(state, slot_index);
        }
    }
}

fn restoration_order(arena: &Arena, slots: &[Slot]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..slots.len())
        .filter(|index| {
            visible(slots, *index) && slots[*index].kept_count() < slots[*index].original.len()
        })
        .collect();
    order.sort_by_key(|index| priority(arena, &slots[*index]));
    order
}

fn restore_whole_lists(state: &mut State) {
    let order = restoration_order(&state.arena, &state.slots);
    for slot_index in order {
        if state.slots[slot_index].kept_count() == 0 {
            continue;
        }
        while let Some(next) = next_element(&state.slots[slot_index]) {
            restore_element(state, slot_index, next, true);
            if fits(state) {
                continue;
            }
            state.slots[slot_index].kept[next] = false;
            let slot = state.slots[slot_index].clone();
            sync(&mut state.arena, &slot);
            break;
        }
    }
}

/// Keeps one tool answer under `MAX_TOOL_TOKENS` by cutting arrays and long texts in place.
pub fn limit_tool_answer_with_boundary(
    boundary: &dyn OutputSchemaBoundary,
    answer: &mut Map<String, Value>,
    schema: &Value,
    hint: &str,
) -> PortResult<()> {
    if estimate_tokens(&serialized(&Value::Object(answer.clone()))) <= MAX_TOOL_TOKENS {
        return Ok(());
    }
    let (mut arena, root) = Arena::new(&Value::Object(answer.clone()));
    let mut clipped = Vec::new();
    clip_strings(&mut arena, root, LONG_STRING_CHARS, "", &mut clipped);
    let mut slots = collect_slots(&arena, schema, root, boundary)?;
    for slot in &mut slots {
        slot.kept = fewest(slot);
    }
    for slot in &slots {
        sync(&mut arena, slot);
    }
    let mut state = State {
        arena,
        root,
        slots,
        hint: hint.to_string(),
        clipped,
    };
    keep_first_elements(&mut state);
    restore_whole_lists(&mut state);
    let mut limit = LONG_STRING_CHARS / 2.0;
    while !fits(&mut state) && limit >= MIN_STRING_CHARS {
        clip_strings(
            &mut state.arena,
            state.root,
            limit.floor(),
            "",
            &mut state.clipped,
        );
        limit /= 2.0;
    }
    measure(&mut state);
    if let Value::Object(object) = state.arena.to_value_at(state.root) {
        *answer = object;
    }
    Ok(())
}

pub fn limit_tool_answer(
    answer: &mut Map<String, Value>,
    schema: &Value,
    hint: &str,
) -> PortResult<()> {
    limit_tool_answer_with_boundary(&JsPointerResolver, answer, schema, hint)
}
