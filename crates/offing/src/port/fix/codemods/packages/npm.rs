//! Port of `src/fix/codemods/packages/npm.ts`.

use crate::port::fix::codemods::packages::ranges::npm_range;
use crate::port::fix::codemods::shared::edits::Edit;
use crate::port::required::CoreResult;

const DEPENDENCY_SECTIONS: [&str; 3] = ["dependencies", "devDependencies", "optionalDependencies"];

#[derive(Clone, Debug, PartialEq)]
enum JsonValue {
    String(String),
    Number(f64),
    Bool(bool),
    Null,
}

impl JsonValue {
    fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
struct JsonNode {
    kind: &'static str,
    value: Option<JsonValue>,
    offset: usize,
    length: usize,
    children: Vec<usize>,
    parent: Option<usize>,
}

struct JsonTree {
    nodes: Vec<JsonNode>,
    root: Option<usize>,
    errors: usize,
}

struct Parser {
    units: Vec<u16>,
    index: usize,
    nodes: Vec<JsonNode>,
    errors: usize,
}

fn push_node(nodes: &mut Vec<JsonNode>, parent: Option<usize>, node: JsonNode) -> usize {
    let id = nodes.len();
    nodes.push(node);
    if let Some(parent) = parent {
        nodes[parent].children.push(id);
    }
    id
}

impl Parser {
    fn peek(&self) -> Option<u16> {
        self.units.get(self.index).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(
            self.peek(),
            Some(unit) if matches!(unit as u32, 0x20 | 0x09 | 0x0a | 0x0d | 0xfeff)
        ) {
            self.index += 1;
        }
    }

    fn parse_value(&mut self, parent: Option<usize>) -> Option<usize> {
        self.skip_ws();
        let unit = self.peek()?;
        let start = self.index;
        let ascii = u8::try_from(unit).unwrap_or(0);
        match ascii {
            b'{' => self.parse_object(parent),
            b'[' => self.parse_array(parent),
            b'"' => {
                let text = self.parse_string()?;
                let length = self.index - start;
                Some(push_node(
                    &mut self.nodes,
                    parent,
                    JsonNode {
                        kind: "string",
                        value: Some(JsonValue::String(text)),
                        offset: start,
                        length,
                        children: Vec::new(),
                        parent,
                    },
                ))
            }
            b't' => self.parse_literal(parent, "true", JsonValue::Bool(true), "boolean"),
            b'f' => self.parse_literal(parent, "false", JsonValue::Bool(false), "boolean"),
            b'n' => self.parse_literal(parent, "null", JsonValue::Null, "null"),
            b'-' | b'0'..=b'9' => {
                let text = self.parse_number_text();
                let value = text.parse::<f64>().ok();
                let Some(value) = value else {
                    self.errors += 1;
                    return None;
                };
                let length = self.index - start;
                Some(push_node(
                    &mut self.nodes,
                    parent,
                    JsonNode {
                        kind: "number",
                        value: Some(JsonValue::Number(value)),
                        offset: start,
                        length,
                        children: Vec::new(),
                        parent,
                    },
                ))
            }
            _ => {
                self.errors += 1;
                None
            }
        }
    }

    fn parse_literal(
        &mut self,
        parent: Option<usize>,
        word: &str,
        value: JsonValue,
        kind: &'static str,
    ) -> Option<usize> {
        let start = self.index;
        for character in word.chars() {
            if self.peek() != Some(character as u16) {
                self.errors += 1;
                return None;
            }
            self.index += 1;
        }
        let length = self.index - start;
        Some(push_node(
            &mut self.nodes,
            parent,
            JsonNode {
                kind,
                value: Some(value),
                offset: start,
                length,
                children: Vec::new(),
                parent,
            },
        ))
    }

    fn parse_number_text(&mut self) -> String {
        let start = self.index;
        let is_digit = |unit: Option<u16>| matches!(unit, Some(unit) if (unit as u32) >= 48 && (unit as u32) <= 57);
        if self.peek() == Some(b'-' as u16) {
            self.index += 1;
        }
        let mut invalid = false;
        if self.peek() == Some(b'0' as u16) {
            self.index += 1;
            if is_digit(self.peek()) {
                invalid = true;
                while is_digit(self.peek()) {
                    self.index += 1;
                }
            }
        } else if is_digit(self.peek()) {
            while is_digit(self.peek()) {
                self.index += 1;
            }
        } else {
            invalid = true;
        }
        if self.peek() == Some(b'.' as u16) {
            self.index += 1;
            if !is_digit(self.peek()) {
                invalid = true;
            }
            while is_digit(self.peek()) {
                self.index += 1;
            }
        }
        if matches!(self.peek(), Some(unit) if unit == b'e' as u16 || unit == b'E' as u16) {
            self.index += 1;
            if matches!(self.peek(), Some(unit) if unit == b'+' as u16 || unit == b'-' as u16) {
                self.index += 1;
            }
            if !is_digit(self.peek()) {
                invalid = true;
            }
            while is_digit(self.peek()) {
                self.index += 1;
            }
        }
        if invalid {
            self.errors += 1;
        }
        String::from_utf16_lossy(&self.units[start..self.index])
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.peek() != Some(b'"' as u16) {
            return None;
        }
        self.index += 1;
        let mut units: Vec<u16> = Vec::new();
        while let Some(unit) = self.peek() {
            self.index += 1;
            if unit == b'"' as u16 {
                return Some(String::from_utf16_lossy(&units));
            }
            if unit == b'\\' as u16 {
                let escaped = self.peek()?;
                self.index += 1;
                match escaped as u32 {
                    x if x == b'"' as u32 => units.push(b'"' as u16),
                    x if x == b'\\' as u32 => units.push(b'\\' as u16),
                    x if x == b'/' as u32 => units.push(b'/' as u16),
                    x if x == b'b' as u32 => units.push(0x08),
                    x if x == b'f' as u32 => units.push(0x0c),
                    x if x == b'n' as u32 => units.push(b'\n' as u16),
                    x if x == b'r' as u32 => units.push(b'\r' as u16),
                    x if x == b't' as u32 => units.push(b'\t' as u16),
                    x if x == b'u' as u32 => {
                        if self.index + 4 > self.units.len() {
                            self.errors += 1;
                            return None;
                        }
                        let hex = String::from_utf16_lossy(&self.units[self.index..self.index + 4]);
                        self.index += 4;
                        let Ok(code) = u16::from_str_radix(&hex, 16) else {
                            self.errors += 1;
                            return None;
                        };
                        units.push(code);
                    }
                    _ => {
                        self.errors += 1;
                        return None;
                    }
                }
                continue;
            }
            if unit < 0x20 {
                self.errors += 1;
            }
            units.push(unit);
        }
        self.errors += 1;
        None
    }

    fn parse_object(&mut self, parent: Option<usize>) -> Option<usize> {
        let start = self.index;
        self.index += 1;
        let object = push_node(
            &mut self.nodes,
            parent,
            JsonNode {
                kind: "object",
                value: None,
                offset: start,
                length: 0,
                children: Vec::new(),
                parent,
            },
        );
        self.skip_ws();
        if self.peek() == Some(b'}' as u16) {
            self.index += 1;
            self.nodes[object].length = self.index - start;
            return Some(object);
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"' as u16) {
                self.errors += 1;
                return Some(object);
            }
            let property_start = self.index;
            let property = push_node(
                &mut self.nodes,
                None,
                JsonNode {
                    kind: "property",
                    value: None,
                    offset: property_start,
                    length: 0,
                    children: Vec::new(),
                    parent: Some(object),
                },
            );
            self.nodes[object].children.push(property);
            let key_start = self.index;
            let key_text = self.parse_string()?;
            let key = push_node(
                &mut self.nodes,
                Some(property),
                JsonNode {
                    kind: "string",
                    value: Some(JsonValue::String(key_text)),
                    offset: key_start,
                    length: self.index - key_start,
                    children: Vec::new(),
                    parent: Some(property),
                },
            );
            let _ = key;
            self.skip_ws();
            if self.peek() != Some(b':' as u16) {
                self.errors += 1;
                return Some(object);
            }
            self.index += 1;
            let value = self.parse_value(Some(property));
            if value.is_none() {
                return Some(object);
            }
            self.nodes[property].length = self.index - property_start;
            self.skip_ws();
            match self.peek() {
                Some(unit) if unit == b',' as u16 => {
                    self.index += 1;
                    self.skip_ws();
                    if self.peek() == Some(b'}' as u16) {
                        self.errors += 1;
                        self.index += 1;
                        break;
                    }
                }
                Some(unit) if unit == b'}' as u16 => {
                    self.index += 1;
                    break;
                }
                _ => {
                    self.errors += 1;
                    return Some(object);
                }
            }
        }
        self.nodes[object].length = self.index - start;
        Some(object)
    }

    fn parse_array(&mut self, parent: Option<usize>) -> Option<usize> {
        let start = self.index;
        self.index += 1;
        let array = push_node(
            &mut self.nodes,
            parent,
            JsonNode {
                kind: "array",
                value: None,
                offset: start,
                length: 0,
                children: Vec::new(),
                parent,
            },
        );
        self.skip_ws();
        if self.peek() == Some(b']' as u16) {
            self.index += 1;
            self.nodes[array].length = self.index - start;
            return Some(array);
        }
        loop {
            if self.parse_value(Some(array)).is_none() {
                return Some(array);
            }
            self.skip_ws();
            match self.peek() {
                Some(unit) if unit == b',' as u16 => {
                    self.index += 1;
                    self.skip_ws();
                    if self.peek() == Some(b']' as u16) {
                        self.errors += 1;
                        self.index += 1;
                        break;
                    }
                }
                Some(unit) if unit == b']' as u16 => {
                    self.index += 1;
                    break;
                }
                _ => {
                    self.errors += 1;
                    return Some(array);
                }
            }
        }
        self.nodes[array].length = self.index - start;
        Some(array)
    }
}

fn parse_tree(source: &str) -> JsonTree {
    let units: Vec<u16> = source.encode_utf16().collect();
    let mut parser = Parser {
        units,
        index: 0,
        nodes: Vec::new(),
        errors: 0,
    };
    parser.skip_ws();
    let root = parser.parse_value(None);
    parser.skip_ws();
    if parser.index < parser.units.len() {
        parser.errors += 1;
    }
    JsonTree {
        nodes: parser.nodes,
        root,
        errors: parser.errors,
    }
}

impl JsonTree {
    fn node(&self, id: usize) -> &JsonNode {
        &self.nodes[id]
    }

    fn properties(&self, node: Option<usize>, names: &[&str]) -> Vec<usize> {
        let Some(node) = node else {
            return Vec::new();
        };
        self.node(node)
            .children
            .iter()
            .copied()
            .filter(|child| {
                let property = self.node(*child);
                if property.kind != "property" {
                    return false;
                }
                let Some(key) = property.children.first() else {
                    return false;
                };
                self.node(*key)
                    .value
                    .as_ref()
                    .and_then(JsonValue::as_string)
                    .is_some_and(|name| names.contains(&name))
            })
            .collect()
    }

    fn property_name(&self, property: usize) -> Option<&str> {
        let key = *self.node(property).children.first()?;
        self.node(key).value.as_ref().and_then(JsonValue::as_string)
    }

    fn property_value(&self, property: usize) -> Option<usize> {
        self.node(property).children.get(1).copied()
    }
}

fn package_sections(tree: &JsonTree, root: Option<usize>) -> Option<Vec<usize>> {
    let mut names: Vec<&str> = DEPENDENCY_SECTIONS.to_vec();
    names.push("peerDependencies");
    let entries = tree.properties(root, &names);
    let sections: Vec<Option<usize>> = entries
        .iter()
        .map(|entry| tree.property_value(*entry))
        .collect();
    let mut seen = std::collections::HashSet::new();
    if entries.iter().any(|entry| {
        tree.property_name(*entry)
            .is_none_or(|name| !seen.insert(name.to_owned()))
    }) {
        return None;
    }
    if sections
        .iter()
        .any(|section| section.is_none_or(|id| tree.node(id).kind != "object"))
    {
        return None;
    }
    Some(entries)
}

pub fn npm_manifest_edit(
    source: &str,
    from: &str,
    to: &str,
    vers: &str,
) -> CoreResult<Result<Vec<Edit>, String>> {
    let tree = parse_tree(source);
    if tree.errors > 0 {
        return Ok(Err("The package.json is invalid.".to_owned()));
    }
    let sections = package_sections(&tree, tree.root);
    if tree
        .root
        .is_none_or(|root| tree.node(root).kind != "object")
        || sections.is_none()
    {
        return Ok(Err(
            "The package.json dependency sections are ambiguous.".to_owned()
        ));
    }
    let sections = sections.unwrap_or_default();
    if !tree
        .properties(tree.root, &["overrides", "resolutions"])
        .is_empty()
    {
        return Ok(Err(
            "The package.json uses overrides or resolutions.".to_owned()
        ));
    }
    let mut direct: Vec<usize> = Vec::new();
    for entry in &sections {
        if let Some(section) = tree.property_value(*entry) {
            direct.extend(tree.properties(Some(section), &[from, to]));
        }
    }
    if direct
        .iter()
        .any(|entry| tree.property_name(*entry) == Some(to))
    {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let property = direct.first().copied();
    let in_peer = property.is_some_and(|property| {
        tree.node(property)
            .parent
            .and_then(|parent| tree.node(parent).parent)
            .and_then(|grandparent| tree.node(grandparent).children.first().copied())
            .and_then(|key| tree.node(key).value.as_ref())
            .and_then(JsonValue::as_string)
            == Some("peerDependencies")
    });
    if direct.len() != 1 || property.is_none() || in_peer {
        return Ok(Err(
            "The old package does not have one unambiguous direct dependency declaration."
                .to_owned(),
        ));
    }
    let property = property.unwrap_or(0);
    let Some((key, value)) = tree
        .node(property)
        .children
        .first()
        .copied()
        .zip(tree.node(property).children.get(1).copied())
    else {
        return Ok(Err(
            "The old package does not have a string version range.".to_owned()
        ));
    };
    let Some(version_range) = tree
        .node(value)
        .value
        .as_ref()
        .and_then(JsonValue::as_string)
    else {
        return Ok(Err(
            "The old package does not have a string version range.".to_owned()
        ));
    };
    let Some(next) = npm_range(version_range, vers)? else {
        return Ok(Err(
            "The successor version range cannot be represented in the existing npm version style."
                .to_owned(),
        ));
    };
    let key_node = tree.node(key);
    let value_node = tree.node(value);
    Ok(Ok(vec![
        Edit::new(
            key_node.offset,
            key_node.offset + key_node.length,
            serde_json::to_string(to).unwrap_or_default(),
        ),
        Edit::new(
            value_node.offset,
            value_node.offset + value_node.length,
            serde_json::to_string(&next).unwrap_or_default(),
        ),
    ]))
}
