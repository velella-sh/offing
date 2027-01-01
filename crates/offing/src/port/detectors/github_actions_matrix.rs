//! Port of `src/detectors/github-actions-matrix.ts` plus the package-local YAML subset parser.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::required::{js_number, js_trim};

pub const MATRIX_LIMIT: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum ScalarValue {
    String(String),
    Number(serde_json::Number),
    Bool(bool),
    Null,
}

impl ScalarValue {
    pub fn as_js_string(&self) -> String {
        match self {
            ScalarValue::String(text) => text.clone(),
            ScalarValue::Number(number) => js_number(number.as_f64().unwrap_or(f64::NAN)),
            ScalarValue::Bool(flag) => flag.to_string(),
            ScalarValue::Null => "null".to_owned(),
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            ScalarValue::String(text) => Value::String(text.clone()),
            ScalarValue::Number(number) => Value::Number(number.clone()),
            ScalarValue::Bool(flag) => Value::Bool(*flag),
            ScalarValue::Null => Value::Null,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarType {
    Plain,
    QuoteDouble,
    QuoteSingle,
    BlockLiteral,
    BlockFolded,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scalar {
    pub value: ScalarValue,
    pub source: Option<String>,
    pub scalar_type: ScalarType,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapEntry {
    pub key: Node,
    pub value: Node,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Scalar(Scalar),
    Map(Vec<MapEntry>),
    Seq(Vec<Node>),
    Alias(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    pub line: usize,
    pub offset: usize,
}

impl Node {
    pub fn scalar(&self) -> Option<&Scalar> {
        match &self.kind {
            NodeKind::Scalar(scalar) => Some(scalar),
            _ => None,
        }
    }

    pub fn map_entries(&self) -> Option<&[MapEntry]> {
        match &self.kind {
            NodeKind::Map(entries) => Some(entries),
            _ => None,
        }
    }

    pub fn seq_items(&self) -> Option<&[Node]> {
        match &self.kind {
            NodeKind::Seq(items) => Some(items),
            _ => None,
        }
    }

    pub fn is_scalar(&self) -> bool {
        matches!(self.kind, NodeKind::Scalar(_))
    }

    pub fn is_map(&self) -> bool {
        matches!(self.kind, NodeKind::Map(_))
    }

    pub fn is_seq(&self) -> bool {
        matches!(self.kind, NodeKind::Seq(_))
    }
}

#[derive(Clone, Debug)]
pub struct Document {
    pub contents: Node,
    pub anchors: HashMap<String, Node>,
}

fn scalar_node(
    value: ScalarValue,
    source: Option<String>,
    scalar_type: ScalarType,
    line: usize,
    offset: usize,
) -> Node {
    Node {
        kind: NodeKind::Scalar(Scalar {
            value,
            source,
            scalar_type,
        }),
        line,
        offset,
    }
}

fn null_node(line: usize, offset: usize) -> Node {
    scalar_node(ScalarValue::Null, None, ScalarType::Plain, line, offset)
}

fn js_whitespace(character: char) -> bool {
    character.is_whitespace()
        || matches!(
            character,
            '\u{feff}'
                | '\u{00a0}'
                | '\u{1680}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
        )
}

fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn count_leading_spaces(text: &str) -> usize {
    text.bytes().take_while(|byte| *byte == b' ').count()
}

struct YamlLine {
    text: String,
    start: usize,
    line_no: usize,
}

#[derive(Clone, Debug)]
struct YamlLineRef {
    text: String,
    start: usize,
    line_no: usize,
}

impl From<&YamlLine> for YamlLineRef {
    fn from(line: &YamlLine) -> Self {
        Self {
            text: line.text.clone(),
            start: line.start,
            line_no: line.line_no,
        }
    }
}

fn is_blank_line(text: &str) -> bool {
    text.chars().all(js_whitespace)
}

fn is_comment_line(text: &str) -> bool {
    text.trim_start_matches([' ', '\t']).starts_with('#')
}

fn line_indent(text: &str) -> Result<usize, ()> {
    let mut count = 0;
    for character in text.chars() {
        if character == ' ' {
            count += 1;
        } else if character == '\t' {
            return Err(());
        } else {
            break;
        }
    }
    Ok(count)
}

fn is_seq_indicator_at(text: &str, col: usize) -> bool {
    let rest = &text[col..];
    if !rest.starts_with('-') {
        return false;
    }
    match rest[1..].chars().next() {
        None => true,
        Some(character) => character == ' ' || character == '\t',
    }
}

fn skip_spaces(text: &str, col: usize) -> usize {
    let bytes = text.as_bytes();
    let mut index = col;
    while index < bytes.len() && (bytes[index] == b' ' || bytes[index] == b'\t') {
        index += 1;
    }
    index
}

fn strip_plain_comment(text: &str) -> &str {
    let mut previous_whitespace = true;
    for (index, character) in text.char_indices() {
        if character == '#' && previous_whitespace {
            return &text[..index];
        }
        previous_whitespace = js_whitespace(character);
    }
    text
}

fn is_doc_marker_line(text: &str, marker: &str) -> bool {
    let Some(rest) = text.strip_prefix(marker) else {
        return false;
    };
    let tail = rest.trim_start_matches([' ', '\t']);
    tail.is_empty() || tail.starts_with('#')
}

fn find_mapping_colon(text: &str, start: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    let mut chars = text[start..].char_indices().peekable();
    while let Some((offset, character)) = chars.next() {
        let index = start + offset;
        if let Some(active) = quote {
            if active == '"' && character == '\\' {
                chars.next();
            } else if character == active {
                quote = None;
            }
            continue;
        }
        if character == '#' && text[..index].chars().next_back().is_none_or(js_whitespace) {
            return None;
        }
        match character {
            '"' | '\'' => quote = Some(character),
            '[' | '{' => depth += 1,
            ']' | '}' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => {
                let next = text[index + 1..].chars().next();
                match next {
                    None => return Some(index),
                    Some(character) if js_whitespace(character) => return Some(index),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    None
}

fn rest_is_empty_or_comment(rest: &str) -> bool {
    let trimmed = rest.trim_start_matches(js_whitespace);
    trimmed.is_empty() || trimmed.starts_with('#')
}

fn fold_quoted_newline(text: &str, index: &mut usize, value: &mut String) {
    while value.ends_with([' ', '\t']) {
        value.pop();
    }
    let bytes = text.as_bytes();
    let mut breaks = 0usize;
    while *index < bytes.len() && bytes[*index] == b'\n' {
        *index += 1;
        breaks += 1;
        while *index < bytes.len() && (bytes[*index] == b' ' || bytes[*index] == b'\t') {
            *index += 1;
        }
    }
    if breaks == 1 {
        value.push(' ');
    } else {
        for _ in 1..breaks {
            value.push('\n');
        }
    }
}

fn parse_double_quoted(text: &str, start: usize) -> Result<(String, usize), ()> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return Err(());
    }
    let mut index = start + 1;
    let mut value = String::new();
    while index < text.len() {
        let character = text[index..].chars().next().ok_or(())?;
        if character == '"' {
            return Ok((value, index + 1));
        }
        if character == '\n' {
            fold_quoted_newline(text, &mut index, &mut value);
            continue;
        }
        if character == '\\' {
            index += 1;
            let escaped = text[index..].chars().next().ok_or(())?;
            index += escaped.len_utf8();
            if escaped == '\n' {
                while index < text.len() && matches!(text.as_bytes()[index], b' ' | b'\t') {
                    index += 1;
                }
                continue;
            }
            match escaped {
                'n' => value.push('\n'),
                'r' => value.push('\r'),
                't' => value.push('\t'),
                'b' => value.push('\u{0008}'),
                'f' => value.push('\u{000c}'),
                '0' => value.push('\0'),
                '"' => value.push('"'),
                '\\' => value.push('\\'),
                '/' => value.push('/'),
                ' ' => value.push(' '),
                'u' | 'x' | 'U' => {
                    let length = match escaped {
                        'u' => 4,
                        'x' => 2,
                        _ => 8,
                    };
                    let hex = text.get(index..index + length).ok_or(())?;
                    let mut code = u32::from_str_radix(hex, 16).map_err(|_| ())?;
                    index += length;
                    if escaped == 'u' && (0xD800..=0xDBFF).contains(&code) {
                        let low_hex = text
                            .get(index..index + 2)
                            .filter(|prefix| *prefix == "\\u")
                            .and_then(|_| text.get(index + 2..index + 6));
                        if let Some(low_hex) = low_hex
                            && let Ok(low) = u32::from_str_radix(low_hex, 16)
                            && (0xDC00..=0xDFFF).contains(&low)
                        {
                            code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            index += 6;
                        }
                    }
                    value.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                }
                other => value.push(other),
            }
            continue;
        }
        value.push(character);
        index += character.len_utf8();
    }
    Err(())
}

fn parse_single_quoted(text: &str, start: usize) -> Result<(String, usize), ()> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'\'') {
        return Err(());
    }
    let mut index = start + 1;
    let mut value = String::new();
    while index < text.len() {
        let character = text[index..].chars().next().ok_or(())?;
        if character == '\'' {
            if text.as_bytes().get(index + 1) == Some(&b'\'') {
                value.push('\'');
                index += 2;
                continue;
            }
            return Ok((value, index + 1));
        }
        if character == '\n' {
            fold_quoted_newline(text, &mut index, &mut value);
            continue;
        }
        value.push(character);
        index += character.len_utf8();
    }
    Err(())
}

fn parse_quoted_scalar(text: &str, start: usize) -> Result<(String, usize), ()> {
    match text.as_bytes().get(start) {
        Some(b'"') => parse_double_quoted(text, start),
        Some(b'\'') => parse_single_quoted(text, start),
        _ => Err(()),
    }
}

fn quoted_scalar_closed(text: &str, quote: char) -> bool {
    let mut chars = text.chars().peekable();
    if chars.next() != Some(quote) {
        return false;
    }
    while let Some(character) = chars.next() {
        if quote == '"' {
            if character == '\\' {
                chars.next();
            } else if character == '"' {
                return true;
            }
        } else if character == '\'' {
            if chars.peek() == Some(&'\'') {
                chars.next();
            } else {
                return true;
            }
        }
    }
    false
}

fn flow_complete(text: &str) -> Result<bool, ()> {
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    let mut previous_whitespace = true;
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if let Some(active) = quote {
            if active == '"' {
                if character == '\\' {
                    chars.next();
                } else if character == '"' {
                    quote = None;
                }
            } else if character == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                } else {
                    quote = None;
                }
            }
            previous_whitespace = js_whitespace(character);
            continue;
        }
        match character {
            '"' | '\'' => {
                quote = Some(character);
                previous_whitespace = false;
            }
            '#' if previous_whitespace => {
                while let Some(next) = chars.peek().copied() {
                    if next == '\n' {
                        break;
                    }
                    chars.next();
                }
                previous_whitespace = false;
            }
            '[' | '{' => {
                depth += 1;
                previous_whitespace = false;
            }
            ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return Err(());
                }
                previous_whitespace = false;
            }
            '\n' => previous_whitespace = true,
            _ => previous_whitespace = js_whitespace(character),
        }
    }
    Ok(quote.is_none() && depth == 0)
}
fn parse_yaml_number(text: &str) -> Option<(serde_json::Number, bool)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        index += 1;
    }
    let integer_start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    let has_integer = index > integer_start;
    let mut is_float = false;
    if index < bytes.len() && bytes[index] == b'.' {
        is_float = true;
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
    }
    if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
        let saved = index;
        index += 1;
        if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
            index += 1;
        }
        let exponent_start = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if index == exponent_start {
            index = saved;
        } else {
            is_float = true;
        }
    }
    if index != bytes.len() || (!has_integer && !is_float) {
        return None;
    }
    if !is_float && let Ok(number) = text.parse::<i64>() {
        return Some((serde_json::Number::from(number), false));
    }
    let number = text.parse::<f64>().ok()?;
    Some((serde_json::Number::from_f64(number)?, true))
}

fn fold_plain_scalar(raw: &str) -> String {
    let trimmed = raw.trim_matches(js_whitespace);
    let chars: Vec<char> = trimmed.chars().collect();
    let mut out = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        if character != '\n' && character != '\r' {
            out.push(character);
            index += 1;
            continue;
        }
        while out.ends_with([' ', '\t']) {
            out.pop();
        }
        let mut breaks = 0usize;
        while index < chars.len() && matches!(chars[index], ' ' | '\t' | '\n' | '\r') {
            if chars[index] == '\r' {
                breaks += 1;
                index += 1;
                if index < chars.len() && chars[index] == '\n' {
                    index += 1;
                }
            } else if chars[index] == '\n' {
                breaks += 1;
                index += 1;
            } else {
                index += 1;
            }
        }
        if index >= chars.len() {
            break;
        }
        if breaks == 1 {
            out.push(' ');
        } else {
            for _ in 1..breaks {
                out.push('\n');
            }
        }
    }
    out
}

fn plain_scalar_node(raw: &str, line: usize, offset: usize) -> Node {
    let folded = fold_plain_scalar(raw);
    let text = folded.trim_matches(js_whitespace);
    if text.is_empty() || matches!(text, "null" | "Null" | "NULL" | "~") {
        return null_node(line, offset);
    }
    if matches!(text, "true" | "True" | "TRUE") {
        return scalar_node(
            ScalarValue::Bool(true),
            Some(text.to_owned()),
            ScalarType::Plain,
            line,
            offset,
        );
    }
    if matches!(text, "false" | "False" | "FALSE") {
        return scalar_node(
            ScalarValue::Bool(false),
            Some(text.to_owned()),
            ScalarType::Plain,
            line,
            offset,
        );
    }
    if let Some((number, _)) = parse_yaml_number(text) {
        return scalar_node(
            ScalarValue::Number(number),
            Some(text.to_owned()),
            ScalarType::Plain,
            line,
            offset,
        );
    }
    scalar_node(
        ScalarValue::String(text.to_owned()),
        None,
        ScalarType::Plain,
        line,
        offset,
    )
}

fn parse_key_node(raw: &str, line: usize, offset: usize) -> Result<Node, ()> {
    let text = raw.trim_end_matches([' ', '\t']);
    let text = text.trim_start_matches([' ', '\t']);
    if text.is_empty() {
        return Err(());
    }
    if text.starts_with('"') || text.starts_with('\'') {
        let (value, end) = parse_quoted_scalar(text, 0)?;
        let tail = text[end..].trim_start_matches(js_whitespace);
        if !tail.is_empty() {
            return Err(());
        }
        let scalar_type = if text.starts_with('"') {
            ScalarType::QuoteDouble
        } else {
            ScalarType::QuoteSingle
        };
        return Ok(scalar_node(
            ScalarValue::String(value),
            None,
            scalar_type,
            line,
            offset,
        ));
    }
    Ok(plain_scalar_node(text, line, offset))
}

fn key_identity(node: &Node) -> String {
    match node.scalar() {
        Some(Scalar {
            value: ScalarValue::String(text),
            ..
        }) => format!("s:{text}"),
        Some(Scalar {
            value: ScalarValue::Number(number),
            ..
        }) => format!("n:{}", number.as_f64().unwrap_or(0.0)),
        Some(Scalar {
            value: ScalarValue::Bool(flag),
            ..
        }) => format!("b:{flag}"),
        Some(Scalar {
            value: ScalarValue::Null,
            ..
        }) => "null".to_owned(),
        _ => format!("x:{}", key_text(node)),
    }
}

fn aliases_resolved(node: &Node, anchors: &HashMap<String, Node>) -> bool {
    match &node.kind {
        NodeKind::Alias(name) => anchors.contains_key(name),
        NodeKind::Map(entries) => entries.iter().all(|entry| {
            aliases_resolved(&entry.key, anchors) && aliases_resolved(&entry.value, anchors)
        }),
        NodeKind::Seq(items) => items.iter().all(|item| aliases_resolved(item, anchors)),
        NodeKind::Scalar(_) => true,
    }
}

struct Parser {
    lines: Vec<YamlLine>,
    pos: usize,
    anchors: HashMap<String, Node>,
}

impl Parser {
    fn new(lines: Vec<YamlLine>) -> Self {
        Self {
            lines,
            pos: 0,
            anchors: HashMap::new(),
        }
    }

    fn skip_trivia(&mut self) {
        while self.pos < self.lines.len() {
            let text = &self.lines[self.pos].text;
            if is_blank_line(text) || is_comment_line(text) {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn line_ref(&self, index: usize) -> YamlLineRef {
        YamlLineRef::from(&self.lines[index])
    }

    fn parse_root(&mut self) -> Result<Node, ()> {
        self.skip_trivia();
        if self.pos < self.lines.len() && is_doc_marker_line(&self.lines[self.pos].text, "---") {
            self.pos += 1;
            self.skip_trivia();
        }
        if self.pos >= self.lines.len() {
            return Ok(null_node(1, 0));
        }
        if is_doc_marker_line(&self.lines[self.pos].text, "...") {
            return Ok(null_node(1, 0));
        }
        let line = self.line_ref(self.pos);
        let indent = line_indent(&line.text).map_err(|_| ())?;
        let node = self.parse_block_node(indent)?;
        self.skip_trivia();
        if self.pos < self.lines.len() {
            let text = self.lines[self.pos].text.clone();
            if is_doc_marker_line(&text, "...") {
                self.pos += 1;
                self.skip_trivia();
            }
            if self.pos < self.lines.len() {
                return Err(());
            }
        }
        Ok(node)
    }

    fn parse_block_node(&mut self, indent: usize) -> Result<Node, ()> {
        self.skip_trivia();
        if self.pos >= self.lines.len() {
            return Ok(null_node(1, 0));
        }
        let line = self.line_ref(self.pos);
        let line_indent_value = line_indent(&line.text).map_err(|_| ())?;
        if line_indent_value != indent {
            return Err(());
        }
        if is_doc_marker_line(&line.text, "---") || is_doc_marker_line(&line.text, "...") {
            return Err(());
        }
        if is_seq_indicator_at(&line.text, indent) {
            return self.parse_block_seq(indent);
        }
        let content = &line.text[indent..];
        if content.starts_with('[') || content.starts_with('{') {
            let line_index = self.pos;
            let line = self.line_ref(line_index);
            self.pos += 1;
            return self.parse_inline_value(&line.text, line.line_no, line.start, indent, indent);
        }
        if content.starts_with('|') || content.starts_with('>') {
            self.pos += 1;
            return self.parse_block_scalar(line.line_no, line.start + indent, indent, content);
        }
        if find_mapping_colon(&line.text, indent).is_some() {
            return self.parse_block_map(indent);
        }
        let line_index = self.pos;
        self.pos += 1;
        self.parse_inline_value_at(line_index, indent, indent)
    }

    fn parse_block_map(&mut self, indent: usize) -> Result<Node, ()> {
        let start_line = self.line_ref(self.pos);
        let mut entries = Vec::new();
        let mut keys = HashSet::new();
        loop {
            self.skip_trivia();
            if self.pos >= self.lines.len() {
                break;
            }
            let line = self.line_ref(self.pos);
            if is_doc_marker_line(&line.text, "---") || is_doc_marker_line(&line.text, "...") {
                break;
            }
            let line_indent_value = line_indent(&line.text).map_err(|_| ())?;
            if line_indent_value < indent {
                break;
            }
            if line_indent_value > indent {
                return Err(());
            }
            if is_seq_indicator_at(&line.text, indent) {
                break;
            }
            if find_mapping_colon(&line.text, indent).is_none() {
                return Err(());
            }
            let line_index = self.pos;
            let (key, value) = self.parse_map_entry_at(line_index, indent, indent)?;
            if !keys.insert(key_identity(&key)) {
                return Err(());
            }
            entries.push(MapEntry { key, value });
        }
        if entries.is_empty() {
            return Err(());
        }
        Ok(Node {
            kind: NodeKind::Map(entries),
            line: start_line.line_no,
            offset: start_line.start + indent,
        })
    }

    fn parse_map_entry_at(
        &mut self,
        line_index: usize,
        key_col: usize,
        key_indent: usize,
    ) -> Result<(Node, Node), ()> {
        let line = self.line_ref(line_index);
        let text = line.text.clone();
        let colon = find_mapping_colon(&text, key_col).ok_or(())?;
        let key_raw = &text[key_col..colon];
        let key = parse_key_node(key_raw, line.line_no, line.start + key_col)?;
        let value_col = skip_spaces(&text, colon + 1);
        let rest = &text[value_col..];
        self.pos = line_index + 1;
        let value = if rest_is_empty_or_comment(rest) {
            self.parse_child_or_null(key_indent, line.line_no, line.start + colon + 1)?
        } else {
            self.parse_inline_value_at(line_index, value_col, key_indent)?
        };
        Ok((key, value))
    }

    fn parse_child_or_null(
        &mut self,
        parent_indent: usize,
        fallback_line: usize,
        fallback_offset: usize,
    ) -> Result<Node, ()> {
        self.skip_trivia();
        if self.pos < self.lines.len() {
            let line = self.line_ref(self.pos);
            if !is_doc_marker_line(&line.text, "---") && !is_doc_marker_line(&line.text, "...") {
                let indent = line_indent(&line.text).map_err(|_| ())?;
                if indent > parent_indent {
                    return self.parse_block_node(indent);
                }
                if indent == parent_indent && is_seq_indicator_at(&line.text, indent) {
                    return self.parse_block_seq(indent);
                }
            }
        }
        Ok(null_node(fallback_line, fallback_offset))
    }

    fn parse_block_seq(&mut self, indent: usize) -> Result<Node, ()> {
        let start_line = self.line_ref(self.pos);
        let mut items = Vec::new();
        loop {
            self.skip_trivia();
            if self.pos >= self.lines.len() {
                break;
            }
            let line = self.line_ref(self.pos);
            if is_doc_marker_line(&line.text, "---") || is_doc_marker_line(&line.text, "...") {
                break;
            }
            let line_indent_value = line_indent(&line.text).map_err(|_| ())?;
            if line_indent_value < indent {
                break;
            }
            if line_indent_value > indent {
                return Err(());
            }
            if !is_seq_indicator_at(&line.text, indent) {
                break;
            }
            let line_index = self.pos;
            let col = skip_spaces(&line.text, indent + 1);
            let rest = line.text[col..].to_string();
            self.pos = line_index + 1;
            let item = if rest_is_empty_or_comment(&rest) {
                self.skip_trivia();
                let mut nested = None;
                if self.pos < self.lines.len() {
                    let next_text = self.lines[self.pos].text.clone();
                    if !is_doc_marker_line(&next_text, "---")
                        && !is_doc_marker_line(&next_text, "...")
                    {
                        let next_indent = line_indent(&next_text).map_err(|_| ())?;
                        if next_indent > indent {
                            nested = Some(self.parse_block_node(next_indent)?);
                        }
                    }
                }
                match nested {
                    Some(node) => node,
                    None => null_node(line.line_no, line.start + indent),
                }
            } else if find_mapping_colon(&line.text, col).is_some() {
                let key_indent = col;
                let (first_key, first_value) =
                    self.parse_map_entry_at(line_index, col, key_indent)?;
                let mut entries = vec![MapEntry {
                    key: first_key,
                    value: first_value,
                }];
                let mut keys = HashSet::new();
                keys.insert(key_identity(&entries[0].key));
                loop {
                    self.skip_trivia();
                    if self.pos >= self.lines.len() {
                        break;
                    }
                    let next = self.line_ref(self.pos);
                    if is_doc_marker_line(&next.text, "---")
                        || is_doc_marker_line(&next.text, "...")
                    {
                        break;
                    }
                    let next_indent = line_indent(&next.text).map_err(|_| ())?;
                    if next_indent < key_indent {
                        break;
                    }
                    if next_indent > key_indent {
                        return Err(());
                    }
                    if is_seq_indicator_at(&next.text, key_indent)
                        || find_mapping_colon(&next.text, key_indent).is_none()
                    {
                        break;
                    }
                    let next_index = self.pos;
                    let (key, value) =
                        self.parse_map_entry_at(next_index, key_indent, key_indent)?;
                    if !keys.insert(key_identity(&key)) {
                        return Err(());
                    }
                    entries.push(MapEntry { key, value });
                }
                Node {
                    kind: NodeKind::Map(entries),
                    line: line.line_no,
                    offset: line.start + col,
                }
            } else {
                self.parse_inline_value_at(line_index, col, indent)?
            };
            items.push(item);
        }
        if items.is_empty() {
            return Err(());
        }
        Ok(Node {
            kind: NodeKind::Seq(items),
            line: start_line.line_no,
            offset: start_line.start + indent,
        })
    }

    fn parse_inline_value_at(
        &mut self,
        line_index: usize,
        col: usize,
        parent_indent: usize,
    ) -> Result<Node, ()> {
        let line = self.line_ref(line_index);
        let text = line.text;
        self.parse_inline_value(&text, line.line_no, line.start, col, parent_indent)
    }

    fn parse_inline_value(
        &mut self,
        text: &str,
        line_no: usize,
        line_start: usize,
        start_col: usize,
        parent_indent: usize,
    ) -> Result<Node, ()> {
        let mut col = start_col;
        let mut anchors: Vec<String> = Vec::new();
        loop {
            let rest = &text[col..];
            if !rest.starts_with('&') {
                break;
            }
            let mut end = col + 1;
            while end < text.len() {
                let character = text[end..].chars().next().ok_or(())?;
                if js_whitespace(character) || matches!(character, ',' | '[' | ']' | '{' | '}') {
                    break;
                }
                end += character.len_utf8();
            }
            if end == col + 1 {
                return Err(());
            }
            anchors.push(text[col + 1..end].to_owned());
            col = skip_spaces(text, end);
            let remainder = &text[col..];
            if remainder.is_empty() || remainder.trim_start_matches(js_whitespace).starts_with('#')
            {
                let node = self.parse_child_or_null(parent_indent, line_no, line_start + col)?;
                for anchor in anchors {
                    self.anchors.insert(anchor, node.clone());
                }
                return Ok(node);
            }
        }
        let rest = &text[col..];
        if let Some(after_star) = rest.strip_prefix('*') {
            let mut end = col + 1;
            while end < text.len() {
                let character = text[end..].chars().next().ok_or(())?;
                if js_whitespace(character) || matches!(character, ',' | '[' | ']' | '{' | '}') {
                    break;
                }
                end += character.len_utf8();
            }
            if end == col + 1 {
                return Err(());
            }
            let _ = after_star;
            let name = text[col + 1..end].to_owned();
            let after = skip_spaces(text, end);
            let tail = &text[after..];
            if !(tail.is_empty() || tail.trim_start_matches(js_whitespace).starts_with('#')) {
                return Err(());
            }
            let node = Node {
                kind: NodeKind::Alias(name),
                line: line_no,
                offset: line_start + col,
            };
            for anchor in anchors {
                self.anchors.insert(anchor, node.clone());
            }
            return Ok(node);
        }
        let node = if rest.starts_with('|') || rest.starts_with('>') {
            self.parse_block_scalar(line_no, line_start + col, parent_indent, rest)?
        } else if rest.starts_with('[') || rest.starts_with('{') {
            self.parse_flow_multiline(text, line_no, line_start, col)?
        } else if rest.starts_with('"') || rest.starts_with('\'') {
            self.parse_quoted_multiline(text, line_no, line_start, col)?
        } else {
            let plain = strip_plain_comment(rest);
            let trimmed = plain.trim_end_matches(js_whitespace);
            if trimmed.is_empty() {
                null_node(line_no, line_start + col)
            } else {
                plain_scalar_node(trimmed, line_no, line_start + col)
            }
        };
        for anchor in anchors {
            self.anchors.insert(anchor, node.clone());
        }
        Ok(node)
    }

    fn parse_block_scalar(
        &mut self,
        line_no: usize,
        offset: usize,
        parent_indent: usize,
        header: &str,
    ) -> Result<Node, ()> {
        let indicator = header.chars().next().ok_or(())?;
        let mut index = indicator.len_utf8();
        let mut chomp = ' ';
        let mut explicit_indent = None;
        while index < header.len() {
            let character = header[index..].chars().next().ok_or(())?;
            if js_whitespace(character) || character == '#' {
                break;
            }
            match character {
                '-' => {
                    if chomp != ' ' {
                        return Err(());
                    }
                    chomp = '-';
                    index += 1;
                }
                '+' => {
                    if chomp != ' ' {
                        return Err(());
                    }
                    chomp = '+';
                    index += 1;
                }
                '1'..='9' => {
                    if explicit_indent.is_some() {
                        return Err(());
                    }
                    explicit_indent = Some(character as usize - '0' as usize);
                    index += 1;
                }
                _ => return Err(()),
            }
        }
        let tail = header[index..].trim_start_matches(js_whitespace);
        if !(tail.is_empty() || tail.starts_with('#')) {
            return Err(());
        }
        let mut content_indent = explicit_indent.map(|digit| parent_indent + digit);
        if content_indent.is_none() {
            let mut cursor = self.pos;
            while cursor < self.lines.len() {
                let text = &self.lines[cursor].text;
                if is_blank_line(text) {
                    cursor += 1;
                    continue;
                }
                content_indent = Some(count_leading_spaces(text));
                break;
            }
        }
        let indent = content_indent.unwrap_or(parent_indent + 1);
        let mut content: Vec<String> = Vec::new();
        let mut cursor = self.pos;
        while cursor < self.lines.len() {
            let text = &self.lines[cursor].text;
            if is_blank_line(text) {
                content.push(String::new());
                cursor += 1;
                continue;
            }
            let line_indent_value = count_leading_spaces(text);
            if line_indent_value <= parent_indent {
                break;
            }
            if line_indent_value < indent {
                return Err(());
            }
            content.push(text[indent..].to_owned());
            cursor += 1;
        }
        self.pos = cursor;
        let mut raw = if indicator == '|' {
            if content.is_empty() {
                String::new()
            } else {
                format!("{}\n", content.join("\n"))
            }
        } else {
            let mut out = String::new();
            let mut previous_text = false;
            let mut empty_run = 0usize;
            for line in &content {
                if line.is_empty() {
                    empty_run += 1;
                    continue;
                }
                if previous_text {
                    if empty_run > 0 {
                        for _ in 0..empty_run {
                            out.push('\n');
                        }
                    } else {
                        out.push(' ');
                    }
                } else {
                    for _ in 0..empty_run {
                        out.push('\n');
                    }
                }
                out.push_str(line);
                previous_text = true;
                empty_run = 0;
            }
            if !content.is_empty() {
                if content.last().is_some_and(|line| !line.is_empty()) {
                    out.push('\n');
                } else {
                    for _ in 0..empty_run {
                        out.push('\n');
                    }
                }
            }
            out
        };
        raw = match chomp {
            '-' => raw.trim_end_matches('\n').to_owned(),
            '+' => raw,
            _ => {
                let base = raw.trim_end_matches('\n');
                if base.is_empty() {
                    if raw.is_empty() {
                        String::new()
                    } else {
                        "\n".to_owned()
                    }
                } else {
                    format!("{base}\n")
                }
            }
        };
        let scalar_type = if indicator == '|' {
            ScalarType::BlockLiteral
        } else {
            ScalarType::BlockFolded
        };
        Ok(scalar_node(
            ScalarValue::String(raw),
            None,
            scalar_type,
            line_no,
            offset,
        ))
    }

    fn parse_quoted_multiline(
        &mut self,
        text: &str,
        line_no: usize,
        line_start: usize,
        col: usize,
    ) -> Result<Node, ()> {
        let quote = text[col..].chars().next().ok_or(())?;
        let mut combined = text[col..].to_owned();
        loop {
            match parse_quoted_scalar(&combined, 0) {
                Ok((value, end)) => {
                    let after = skip_spaces(&combined, end);
                    let tail = &combined[after..];
                    if !(tail.is_empty() || tail.trim_start_matches(js_whitespace).starts_with('#'))
                    {
                        return Err(());
                    }
                    let scalar_type = if quote == '"' {
                        ScalarType::QuoteDouble
                    } else {
                        ScalarType::QuoteSingle
                    };
                    return Ok(scalar_node(
                        ScalarValue::String(value),
                        None,
                        scalar_type,
                        line_no,
                        line_start + col,
                    ));
                }
                Err(()) => {
                    if quoted_scalar_closed(&combined, quote) {
                        return Err(());
                    }
                    if self.pos >= self.lines.len() {
                        return Err(());
                    }
                    let next = self.line_ref(self.pos);
                    combined.push('\n');
                    combined.push_str(&next.text);
                    self.pos += 1;
                }
            }
        }
    }

    fn parse_flow_multiline(
        &mut self,
        text: &str,
        line_no: usize,
        line_start: usize,
        col: usize,
    ) -> Result<Node, ()> {
        let mut combined = text[col..].to_owned();
        let mut line_starts = vec![0usize];
        let mut line_numbers = vec![line_no];
        let mut doc_starts = vec![line_start + col];
        loop {
            if flow_complete(&combined)? {
                break;
            }
            if self.pos >= self.lines.len() {
                return Err(());
            }
            let next = self.line_ref(self.pos);
            line_starts.push(combined.len() + 1);
            line_numbers.push(next.line_no);
            doc_starts.push(next.start);
            combined.push('\n');
            combined.push_str(&next.text);
            self.pos += 1;
        }
        let mut flow = Flow {
            text: combined,
            pos: 0,
            line_starts,
            line_numbers,
            doc_starts,
            anchors: &mut self.anchors,
        };
        let node = flow.parse_value()?;
        flow.skip_ws();
        let tail = &flow.text[flow.pos..];
        let trimmed = tail.trim_start_matches(js_whitespace);
        if !(trimmed.is_empty() || trimmed.starts_with('#')) {
            return Err(());
        }
        Ok(node)
    }
}

struct Flow<'a> {
    text: String,
    pos: usize,
    line_starts: Vec<usize>,
    line_numbers: Vec<usize>,
    doc_starts: Vec<usize>,
    anchors: &'a mut HashMap<String, Node>,
}

impl Flow<'_> {
    fn position(&self, pos: usize) -> (usize, usize) {
        let index = match self.line_starts.binary_search(&pos) {
            Ok(index) => index,
            Err(index) => index.saturating_sub(1),
        };
        let line = self.line_numbers[index];
        let offset = self.doc_starts[index] + (pos - self.line_starts[index]);
        (line, offset)
    }

    fn skip_ws(&mut self) {
        loop {
            while self.pos < self.text.len() {
                let character = self.text[self.pos..].chars().next().unwrap();
                if js_whitespace(character) {
                    self.pos += character.len_utf8();
                } else {
                    break;
                }
            }
            if self.text[self.pos..].starts_with('#') {
                while self.pos < self.text.len() {
                    let character = self.text[self.pos..].chars().next().unwrap();
                    if character == '\n' {
                        break;
                    }
                    self.pos += character.len_utf8();
                }
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> Result<Node, ()> {
        self.skip_ws();
        if self.pos >= self.text.len() {
            return Err(());
        }
        let character = self.text[self.pos..].chars().next().ok_or(())?;
        if character == '&' {
            let mut end = self.pos + 1;
            while end < self.text.len() {
                let next = self.text[end..].chars().next().ok_or(())?;
                if js_whitespace(next) || matches!(next, ',' | '[' | ']' | '{' | '}') {
                    break;
                }
                end += next.len_utf8();
            }
            if end == self.pos + 1 {
                return Err(());
            }
            let name = self.text[self.pos + 1..end].to_owned();
            self.pos = end;
            self.skip_ws();
            let node = self.parse_value()?;
            self.anchors.insert(name, node.clone());
            return Ok(node);
        }
        if character == '*' {
            let mut end = self.pos + 1;
            while end < self.text.len() {
                let next = self.text[end..].chars().next().ok_or(())?;
                if js_whitespace(next) || matches!(next, ',' | '[' | ']' | '{' | '}') {
                    break;
                }
                end += next.len_utf8();
            }
            if end == self.pos + 1 {
                return Err(());
            }
            let name = self.text[self.pos + 1..end].to_owned();
            let (line, offset) = self.position(self.pos);
            let node = Node {
                kind: NodeKind::Alias(name),
                line,
                offset,
            };
            self.pos = end;
            return Ok(node);
        }
        match character {
            '[' => self.parse_seq(),
            '{' => self.parse_map(),
            '"' | '\'' => {
                let start = self.pos;
                let (value, end) = parse_quoted_scalar(&self.text, start)?;
                self.pos = end;
                let scalar_type = if character == '"' {
                    ScalarType::QuoteDouble
                } else {
                    ScalarType::QuoteSingle
                };
                let (line, offset) = self.position(start);
                Ok(scalar_node(
                    ScalarValue::String(value),
                    None,
                    scalar_type,
                    line,
                    offset,
                ))
            }
            _ => {
                let start = self.pos;
                let mut previous_whitespace = false;
                while self.pos < self.text.len() {
                    let current = self.text[self.pos..].chars().next().ok_or(())?;
                    if matches!(current, ',' | ']' | '}') || (current == '#' && previous_whitespace)
                    {
                        break;
                    }
                    previous_whitespace = js_whitespace(current);
                    self.pos += current.len_utf8();
                }
                let raw = self.text[start..self.pos].trim_matches(js_whitespace);
                if raw.is_empty() {
                    return Err(());
                }
                let (line, offset) = self.position(start);
                Ok(plain_scalar_node(raw, line, offset))
            }
        }
    }

    fn parse_seq(&mut self) -> Result<Node, ()> {
        let start = self.pos;
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.pos >= self.text.len() {
                return Err(());
            }
            let character = self.text[self.pos..].chars().next().ok_or(())?;
            if character == ']' {
                self.pos += 1;
                break;
            }
            let item = self.parse_value()?;
            items.push(item);
            self.skip_ws();
            if self.pos >= self.text.len() {
                return Err(());
            }
            let separator = self.text[self.pos..].chars().next().ok_or(())?;
            if separator == ',' {
                self.pos += 1;
                continue;
            }
            if separator == ']' {
                self.pos += 1;
                break;
            }
            return Err(());
        }
        let (line, offset) = self.position(start);
        Ok(Node {
            kind: NodeKind::Seq(items),
            line,
            offset,
        })
    }

    fn parse_map(&mut self) -> Result<Node, ()> {
        let start = self.pos;
        self.pos += 1;
        let mut entries = Vec::new();
        let mut keys = HashSet::new();
        loop {
            self.skip_ws();
            if self.pos >= self.text.len() {
                return Err(());
            }
            let character = self.text[self.pos..].chars().next().ok_or(())?;
            if character == '}' {
                self.pos += 1;
                break;
            }
            let key = self.parse_map_key()?;
            self.skip_ws();
            if !self.text[self.pos..].starts_with(':') {
                return Err(());
            }
            self.pos += 1;
            self.skip_ws();
            let next = self.text[self.pos..].chars().next().ok_or(())?;
            let value = if next == ',' || next == '}' {
                let (line, offset) = self.position(self.pos);
                null_node(line, offset)
            } else {
                self.parse_value()?
            };
            if !keys.insert(key_identity(&key)) {
                return Err(());
            }
            entries.push(MapEntry { key, value });
            self.skip_ws();
            if self.pos >= self.text.len() {
                return Err(());
            }
            let separator = self.text[self.pos..].chars().next().ok_or(())?;
            if separator == ',' {
                self.pos += 1;
                continue;
            }
            if separator == '}' {
                self.pos += 1;
                break;
            }
            return Err(());
        }
        let (line, offset) = self.position(start);
        Ok(Node {
            kind: NodeKind::Map(entries),
            line,
            offset,
        })
    }

    fn parse_map_key(&mut self) -> Result<Node, ()> {
        self.skip_ws();
        let start = self.pos;
        if self.pos >= self.text.len() {
            return Err(());
        }
        let character = self.text[self.pos..].chars().next().ok_or(())?;
        if character == '"' || character == '\'' {
            let (value, end) = parse_quoted_scalar(&self.text, start)?;
            self.pos = end;
            let scalar_type = if character == '"' {
                ScalarType::QuoteDouble
            } else {
                ScalarType::QuoteSingle
            };
            let (line, offset) = self.position(start);
            return Ok(scalar_node(
                ScalarValue::String(value),
                None,
                scalar_type,
                line,
                offset,
            ));
        }
        while self.pos < self.text.len() {
            let current = self.text[self.pos..].chars().next().ok_or(())?;
            if matches!(current, ':' | ',' | '}' | ']') {
                break;
            }
            self.pos += current.len_utf8();
        }
        let raw = self.text[start..self.pos].trim_matches(js_whitespace);
        if raw.is_empty() {
            return Err(());
        }
        let (line, offset) = self.position(start);
        Ok(plain_scalar_node(raw, line, offset))
    }
}
pub fn parse_document(contents: &str) -> Option<Document> {
    let stripped = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    if stripped
        .chars()
        .any(|character| (character as u32) < 0x20 && !matches!(character, '\n' | '\r' | '\t'))
    {
        return None;
    }
    let mut lines = Vec::new();
    if !stripped.is_empty() {
        let parts: Vec<&str> = stripped.split('\n').collect();
        let count = if stripped.ends_with('\n') {
            parts.len() - 1
        } else {
            parts.len()
        };
        let mut start = 0usize;
        for (index, piece) in parts[..count].iter().enumerate() {
            let text = piece.strip_suffix('\r').unwrap_or(piece);
            lines.push(YamlLine {
                text: text.to_owned(),
                start,
                line_no: index + 1,
            });
            start += piece.len() + 1;
        }
    }
    let mut parser = Parser::new(lines);
    let node = parser.parse_root().ok()?;
    if !aliases_resolved(&node, &parser.anchors) {
        return None;
    }
    Some(Document {
        contents: node,
        anchors: parser.anchors,
    })
}

pub fn scalar_key_text(value: &ScalarValue) -> String {
    value.as_js_string()
}

pub fn map_get<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    let entries = node.map_entries()?;
    entries.iter().find_map(|entry| match &entry.key.kind {
        NodeKind::Scalar(Scalar {
            value: ScalarValue::String(text),
            ..
        }) if text == key => Some(&entry.value),
        _ => None,
    })
}

pub fn key_text(key: &Node) -> String {
    match &key.kind {
        NodeKind::Scalar(scalar) => scalar.value.as_js_string(),
        _ => "[object Object]".to_owned(),
    }
}

pub fn follow(document: &Document, node: Option<&Node>) -> Option<Node> {
    let mut current = node?.clone();
    let mut depth = 0usize;
    while let NodeKind::Alias(name) = &current.kind {
        if depth > 100 {
            return None;
        }
        current = document.anchors.get(name)?.clone();
        depth += 1;
    }
    Some(current)
}

pub fn child(document: &Document, node: Option<&Node>, key: &str) -> Option<Node> {
    let node = node?;
    if !node.is_map() {
        return None;
    }
    let value = map_get(node, key)?;
    follow(document, Some(value))
}

fn to_js_with_depth(document: &Document, node: &Node, depth: usize) -> Value {
    if depth > 200 {
        return Value::Null;
    }
    match &node.kind {
        NodeKind::Scalar(scalar) => scalar.value.to_json(),
        NodeKind::Map(entries) => {
            let mut map = serde_json::Map::new();
            for entry in entries {
                let key = key_text(&entry.key);
                let value = to_js_with_depth(document, &entry.value, depth + 1);
                map.insert(key, value);
            }
            Value::Object(map)
        }
        NodeKind::Seq(items) => Value::Array(
            items
                .iter()
                .map(|item| to_js_with_depth(document, item, depth + 1))
                .collect(),
        ),
        NodeKind::Alias(_) => match follow(document, Some(node)) {
            Some(resolved) if !matches!(resolved.kind, NodeKind::Alias(_)) => {
                to_js_with_depth(document, &resolved, depth + 1)
            }
            _ => Value::Null,
        },
    }
}

pub fn to_js(document: &Document, node: &Node) -> Value {
    to_js_with_depth(document, node, 0)
}

fn values_equal(left: &Value, right: &Value) -> bool {
    if let (Some(a), Some(b)) = (left.as_f64(), right.as_f64())
        && left.is_number()
        && right.is_number()
    {
        return a == b;
    }
    left == right
}

fn value_entries(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Object(map) => map.iter().map(|(key, item)| (key.clone(), item)).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(index, item)| (index.to_string(), item))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn contains(value: &Value, rule: &Value) -> bool {
    if !(rule.is_object() || rule.is_array()) {
        return values_equal(value, rule);
    }
    if !(value.is_object() || value.is_array()) {
        return false;
    }
    let parts = value_entries(value);
    value_entries(rule).into_iter().all(|(key, part)| {
        parts
            .iter()
            .find(|(candidate, _)| candidate == &key)
            .is_some_and(|(_, candidate)| contains(candidate, part))
    })
}

pub fn matches(document: &Document, value: Option<&Node>, rule: &Node) -> bool {
    let Some(value) = value else {
        return false;
    };
    contains(&to_js(document, value), &to_js(document, rule))
}

pub fn runtime_input_text(node: &Node) -> Option<String> {
    let scalar = node.scalar()?;
    match &scalar.value {
        ScalarValue::String(text) => Some(js_trim(text).to_owned()),
        ScalarValue::Number(number) => {
            let text = scalar
                .source
                .clone()
                .unwrap_or_else(|| js_number(number.as_f64().unwrap_or(f64::NAN)));
            Some(js_trim(&text).to_owned())
        }
        ScalarValue::Bool(_) | ScalarValue::Null => None,
    }
}

pub type Combination = Vec<(String, Node)>;

pub struct Entries {
    pub entries: Vec<Combination>,
    pub dynamic: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub combinations: Vec<Combination>,
    pub dynamic: bool,
}

fn combo_get<'a>(combination: &'a Combination, key: &str) -> Option<&'a Node> {
    combination
        .iter()
        .find(|(candidate, _)| candidate == key)
        .map(|(_, node)| node)
}

fn combo_set(combination: &mut Combination, key: String, value: Node) {
    if let Some((_, slot)) = combination
        .iter_mut()
        .find(|(candidate, _)| candidate == &key)
    {
        *slot = value;
    } else {
        combination.push((key, value));
    }
}

fn vectors_of(document: &Document, matrix: &Node) -> Vec<(String, Vec<Node>)> {
    let Some(entries) = matrix.map_entries() else {
        return Vec::new();
    };
    let mut vectors = Vec::new();
    for entry in entries {
        let key = key_text(&entry.key);
        let Some(value) = follow(document, Some(&entry.value)) else {
            continue;
        };
        if key == "include" || key == "exclude" {
            continue;
        }
        let values = if value.is_seq() {
            value
                .seq_items()
                .unwrap_or(&[])
                .iter()
                .filter_map(|item| follow(document, Some(item)))
                .collect()
        } else {
            vec![value]
        };
        vectors.push((key, values));
    }
    vectors
}

fn entries_of(document: &Document, node: Option<&Node>) -> Entries {
    let Some(node) = node else {
        return Entries {
            entries: Vec::new(),
            dynamic: false,
        };
    };
    if !node.is_seq() {
        return Entries {
            entries: Vec::new(),
            dynamic: true,
        };
    }
    let items: Vec<Option<Node>> = node
        .seq_items()
        .unwrap_or(&[])
        .iter()
        .map(|item| follow(document, Some(item)))
        .collect();
    let maps: Vec<Node> = items
        .iter()
        .filter_map(|item| item.as_ref().filter(|node| node.is_map()).cloned())
        .collect();
    let entries = maps
        .iter()
        .map(|map| {
            map.map_entries()
                .unwrap_or(&[])
                .iter()
                .filter_map(|pair| {
                    follow(document, Some(&pair.value)).map(|value| (key_text(&pair.key), value))
                })
                .collect::<Combination>()
        })
        .collect();
    Entries {
        entries,
        dynamic: maps.len() < items.len(),
    }
}

fn apply_include(
    document: &Document,
    combinations: &mut Vec<Combination>,
    entries: &[Combination],
    vector_keys: &HashSet<String>,
) {
    let original_len = combinations.len();
    for entry in entries {
        let targets: Vec<usize> = (0..original_len)
            .filter(|index| {
                entry.iter().all(|(key, node)| {
                    !vector_keys.contains(key)
                        || matches(document, combo_get(&combinations[*index], key), node)
                })
            })
            .collect();
        if targets.is_empty() {
            combinations.push(entry.clone());
        }
        for index in targets {
            for (key, node) in entry {
                if !vector_keys.contains(key) {
                    combo_set(&mut combinations[index], key.clone(), node.clone());
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct JobEntry {
    pub key: Option<Node>,
    pub value: Node,
}

pub fn job_entries(root: &Node) -> Vec<JobEntry> {
    if let Some(jobs) = map_get(root, "jobs")
        && let Some(entries) = jobs.map_entries()
    {
        return entries
            .iter()
            .map(|entry| JobEntry {
                key: Some(entry.key.clone()),
                value: entry.value.clone(),
            })
            .collect();
    }
    if let Some(runs) = map_get(root, "runs")
        && runs.is_map()
    {
        let composite = map_get(runs, "using").is_some_and(|node| {
                matches!(&node.kind, NodeKind::Scalar(Scalar { value: ScalarValue::String(text), .. }) if text == "composite")
            });
        if composite {
            return vec![JobEntry {
                key: None,
                value: runs.clone(),
            }];
        }
    }
    Vec::new()
}

pub fn expand_matrix(document: &Document, job: &Node) -> Option<Matrix> {
    let strategy = child(document, Some(job), "strategy")?;
    let matrix = child(document, Some(&strategy), "matrix")?;
    if !matrix.is_map() {
        return Some(Matrix {
            combinations: Vec::new(),
            dynamic: true,
        });
    }
    let vectors = vectors_of(document, &matrix);
    let mut size: u128 = 1;
    for (_, values) in &vectors {
        size = size.saturating_mul(values.len() as u128);
    }
    if size > MATRIX_LIMIT as u128 {
        return Some(Matrix {
            combinations: Vec::new(),
            dynamic: true,
        });
    }
    let mut combinations: Vec<Combination> = if vectors.is_empty() {
        Vec::new()
    } else {
        vec![Vec::new()]
    };
    for (key, values) in &vectors {
        let mut next = Vec::new();
        for combination in &combinations {
            for value in values {
                let mut copied = combination.clone();
                combo_set(&mut copied, key.clone(), value.clone());
                next.push(copied);
            }
        }
        combinations = next;
    }
    let exclude = entries_of(document, child(document, Some(&matrix), "exclude").as_ref());
    combinations.retain(|combination| {
        !exclude.entries.iter().any(|rule| {
            rule.iter()
                .all(|(key, node)| matches(document, combo_get(combination, key), node))
        })
    });
    let include = entries_of(document, child(document, Some(&matrix), "include").as_ref());
    let vector_keys: HashSet<String> = vectors.iter().map(|(key, _)| key.clone()).collect();
    apply_include(document, &mut combinations, &include.entries, &vector_keys);
    let truncated = combinations.len() > MATRIX_LIMIT;
    if truncated {
        combinations.truncate(MATRIX_LIMIT);
    }
    Some(Matrix {
        combinations,
        dynamic: include.dynamic || exclude.dynamic || truncated,
    })
}

#[derive(Clone, Debug, PartialEq)]
struct Substitution {
    text: String,
    source: Option<Node>,
    missing: bool,
}

pub struct InputScope<'a> {
    pub document: &'a Document,
    pub matrix: Option<Matrix>,
    pub env: Vec<Option<Node>>,
}

impl Clone for InputScope<'_> {
    fn clone(&self) -> Self {
        Self {
            document: self.document,
            matrix: self.matrix.clone(),
            env: self.env.clone(),
        }
    }
}

fn lookup(
    scope: &InputScope,
    context: &str,
    path: &[String],
    combination: Option<&Combination>,
) -> Option<Node> {
    let head = path.first().map(String::as_str).unwrap_or("");
    let mut current: Option<Node> = if context == "matrix" {
        combination.and_then(|combination| combo_get(combination, head).cloned())
    } else {
        scope
            .env
            .iter()
            .filter_map(|env| env.as_ref())
            .find_map(|env| child(scope.document, Some(env), head))
    };
    for key in path.iter().skip(1) {
        let node = current?;
        current = child(scope.document, Some(&node), key);
    }
    current
}

fn substitute(
    scope: &InputScope,
    raw: &str,
    combination: Option<&Combination>,
    in_env: bool,
) -> Substitution {
    static REFERENCE: OnceLock<Regex> = OnceLock::new();
    let regex = REFERENCE.get_or_init(|| {
        Regex::new(r"\$\{\{\s*(matrix|env)((?:\.[A-Za-z0-9_-]+)+)\s*\}\}")
            .expect("matrix reference regex")
    });
    let mut text = String::new();
    let mut last = 0usize;
    let mut source: Option<Node> = None;
    let mut missing = false;
    for captures in regex.captures_iter(raw) {
        let matched = captures.get(0).expect("full match");
        text.push_str(&raw[last..matched.start()]);
        last = matched.end();
        let context = captures.get(1).expect("context").as_str();
        let path_text = captures.get(2).expect("path").as_str();
        if context == "env" && in_env {
            text.push_str(matched.as_str());
            continue;
        }
        let path: Vec<String> = path_text[1..].split('.').map(str::to_owned).collect();
        let Some(node) = lookup(scope, context, &path, combination) else {
            if context == "matrix" {
                missing = true;
            }
            text.push_str(matched.as_str());
            continue;
        };
        let mut value = if node.is_scalar() {
            runtime_input_text(&node).or_else(|| {
                Some(
                    node.scalar()
                        .map(|scalar| scalar.value.as_js_string())
                        .unwrap_or_default(),
                )
            })
        } else {
            None
        };
        let mut from = node.clone();
        if let Some(inner_value) = &value
            && context == "env"
        {
            let inner = substitute(scope, inner_value, combination, true);
            missing |= inner.missing;
            value = Some(inner.text);
            from = inner.source.unwrap_or(node);
        }
        let Some(value) = value else {
            text.push_str(matched.as_str());
            continue;
        };
        if source.is_none() {
            source = Some(from);
        }
        text.push_str(&value);
    }
    text.push_str(&raw[last..]);
    Substitution {
        text,
        source,
        missing,
    }
}

fn uses_matrix(scope: &InputScope, raw: &str) -> bool {
    static REFERENCE: OnceLock<Regex> = OnceLock::new();
    static MATRIX_IN_TEXT: OnceLock<Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        Regex::new(r"\$\{\{\s*(matrix|env)((?:\.[A-Za-z0-9_-]+)+)\s*\}\}")
            .expect("matrix reference regex")
    });
    let matrix_in_text =
        MATRIX_IN_TEXT.get_or_init(|| Regex::new(r"\$\{\{\s*matrix\.").expect("matrix text regex"));
    reference.captures_iter(raw).any(|captures| {
        let context = captures.get(1).expect("context").as_str();
        if context == "matrix" {
            return true;
        }
        let path_text = captures.get(2).expect("path").as_str();
        let path: Vec<String> = path_text[1..].split('.').map(str::to_owned).collect();
        let node = lookup(scope, "env", &path, None);
        node.and_then(|node| {
            node.scalar()
                .map(|scalar| matrix_in_text.is_match(&scalar.value.as_js_string()))
        })
        .unwrap_or(false)
    })
}

pub fn label(document: &Document, combination: &Combination) -> String {
    combination
        .iter()
        .map(|(key, node)| {
            let value = if node.is_scalar() {
                runtime_input_text(node)
            } else {
                None
            };
            let shown = value.unwrap_or_else(|| {
                serde_json::to_string(&to_js(document, node)).unwrap_or_else(|_| "null".to_owned())
            });
            format!("{key}={shown}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedInput {
    pub value: String,
    pub line: usize,
    pub expression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combinations: Option<Vec<String>>,
}

fn resolve_one(
    scope: &InputScope,
    node: &Node,
    raw: &str,
    combination: Option<&Combination>,
) -> Option<ResolvedInput> {
    let found = substitute(scope, raw, combination, false);
    if found.missing && combination.is_some() {
        return None;
    }
    let expression = found.text.contains("${{");
    let line = if expression || raw.contains('\n') || found.source.is_none() {
        node.line
    } else {
        found
            .source
            .as_ref()
            .map(|source| source.line)
            .unwrap_or(node.line)
    };
    Some(ResolvedInput {
        value: if expression {
            raw.to_owned()
        } else {
            found.text
        },
        line,
        expression,
        combinations: None,
    })
}

fn result_key(value: &str, line: usize) -> String {
    serde_json::to_string(&Value::Array(vec![
        Value::String(value.to_owned()),
        Value::from(line as u64),
    ]))
    .unwrap_or_default()
}

pub fn resolve_input(scope: &InputScope, node: &Node) -> Vec<ResolvedInput> {
    let Some(raw) = runtime_input_text(node) else {
        return Vec::new();
    };
    if raw.is_empty() {
        return Vec::new();
    }
    if !raw.contains("${{") {
        return vec![ResolvedInput {
            value: raw,
            line: node.line,
            expression: false,
            combinations: None,
        }];
    }
    let matrix = if uses_matrix(scope, &raw) {
        scope.matrix.as_ref()
    } else {
        None
    };
    let mut results: Vec<(String, ResolvedInput)> = Vec::new();
    let mut resolved = 0usize;
    let mut handle = |found: ResolvedInput, combination: Option<&Combination>| {
        resolved += 1;
        let key = result_key(&found.value, found.line);
        if let Some((_, entry)) = results.iter_mut().find(|(candidate, _)| candidate == &key) {
            if let Some(combination) = combination {
                entry
                    .combinations
                    .get_or_insert_with(Vec::new)
                    .push(label(scope.document, combination));
            }
        } else {
            let mut entry = found;
            if let Some(combination) = combination {
                entry.combinations = Some(vec![label(scope.document, combination)]);
            }
            results.push((key, entry));
        }
    };
    match matrix {
        Some(matrix) => {
            for combination in &matrix.combinations {
                if let Some(found) = resolve_one(scope, node, &raw, Some(combination)) {
                    handle(found, Some(combination));
                }
            }
        }
        None => {
            if let Some(found) = resolve_one(scope, node, &raw, None) {
                handle(found, None);
            }
        }
    }
    let unknown = matrix.is_some_and(|matrix| matrix.dynamic || resolved == 0);
    let mut output: Vec<ResolvedInput> = results.into_iter().map(|(_, entry)| entry).collect();
    if unknown {
        output.push(ResolvedInput {
            value: raw,
            line: node.line,
            expression: true,
            combinations: None,
        });
    }
    output
        .into_iter()
        .filter(|entry| !entry.value.is_empty())
        .collect()
}

pub fn matrix_note(combinations: Option<&[String]>) -> String {
    let Some(combinations) = combinations else {
        return String::new();
    };
    if combinations.is_empty() {
        return String::new();
    }
    let shown = combinations
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    let more = if combinations.len() > 3 {
        format!("; and {} more", combinations.len() - 3)
    } else {
        String::new()
    };
    format!(" (matrix: {shown}{more})")
}

pub(crate) fn utf16_len(text: &str) -> usize {
    js_len(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workflow_matrix(matrix: &str) -> String {
        format!(
            "jobs:\n  test:\n    strategy:\n      matrix:\n{matrix}    steps:\n      - uses: actions/setup-node@v6\n        with:\n          node-version: ${{{{ matrix.node }}}}\n"
        )
    }

    #[test]
    fn parses_scalars_lines_and_flow_without_losing_number_source() {
        let document = parse_document("a: 16.10\nb: true\nc: yes\nd: [x, {node: 16}]\n").unwrap();
        let a = map_get(&document.contents, "a").unwrap();
        assert_eq!(runtime_input_text(a).as_deref(), Some("16.10"));
        assert_eq!(to_js(&document, a), serde_json::json!(16.1));
        let b = map_get(&document.contents, "b").unwrap();
        assert_eq!(runtime_input_text(b), None);
        assert_eq!(to_js(&document, b), serde_json::json!(true));
        let c = map_get(&document.contents, "c").unwrap();
        assert_eq!(runtime_input_text(c).as_deref(), Some("yes"));
        let d = map_get(&document.contents, "d").unwrap();
        assert_eq!(to_js(&document, d), serde_json::json!(["x", {"node": 16}]));
        assert_eq!(a.line, 1);
        assert!(parse_document("a: [unclosed").is_none());
        assert!(parse_document("a: 1\na: 2\n").is_none());
        assert!(parse_document("a: 1\n---\nb: 2\n").is_none());
    }

    #[test]
    fn supports_anchors_aliases_and_block_scalars() {
        let document = parse_document(
            "base: &old extensions/v1beta1\napiVersion: *old\nk: |\n  a\n  b\nf: >\n  c\n  d\n",
        )
        .unwrap();
        let api = map_get(&document.contents, "apiVersion").unwrap();
        let resolved = follow(&document, Some(api)).unwrap();
        assert_eq!(
            runtime_input_text(&resolved).as_deref(),
            Some("extensions/v1beta1")
        );
        let literal = map_get(&document.contents, "k").unwrap();
        assert_eq!(runtime_input_text(literal).as_deref(), Some("a\nb"));
        let folded = map_get(&document.contents, "f").unwrap();
        assert_eq!(runtime_input_text(folded).as_deref(), Some("c d"));
        assert_eq!(literal.line, 3);
        assert_eq!(folded.line, 6);
    }

    #[test]
    fn expands_include_and_exclude_with_lines() {
        let contents = workflow_matrix(
            "        os: [a, b]\n        node: [16, 99]\n        exclude:\n          - node: 16\n            os: b\n        include:\n          - os: c\n            node: 18\n          - os: a\n            extra: yes\n",
        );
        let document = parse_document(&contents).unwrap();
        let jobs = map_get(&document.contents, "jobs").unwrap();
        let job = jobs.map_entries().unwrap()[0].value.clone();
        let matrix = expand_matrix(&document, &job).unwrap();
        assert!(!matrix.dynamic);
        assert_eq!(matrix.combinations.len(), 4);
        let labels: Vec<String> = matrix
            .combinations
            .iter()
            .map(|combination| label(&document, combination))
            .collect();
        assert_eq!(
            labels,
            [
                "os=a, node=16, extra=yes",
                "os=a, node=99, extra=yes",
                "os=b, node=99",
                "os=c, node=18",
            ]
        );
        let with = map_get(&job, "steps").unwrap().seq_items().unwrap()[0]
            .map_entries()
            .unwrap()
            .iter()
            .find(|entry| key_text(&entry.key) == "with")
            .unwrap()
            .value
            .clone();
        let node = map_get(&with, "node-version").unwrap();
        let scope = InputScope {
            document: &document,
            matrix: Some(matrix),
            env: Vec::new(),
        };
        let resolved = resolve_input(&scope, node);
        assert_eq!(
            resolved
                .iter()
                .map(|entry| (entry.line, entry.value.as_str()))
                .collect::<Vec<_>>(),
            [(6, "16"), (6, "99"), (12, "18")]
        );
        assert_eq!(
            resolved[0].combinations.as_deref(),
            Some(&["os=a, node=16, extra=yes".to_owned()][..])
        );
    }

    #[test]
    fn resolves_env_through_matrix_and_handles_dynamic_and_limit() {
        let workflow = "env:\n  NODE: 24\njobs:\n  test:\n    strategy:\n      matrix:\n        node: [16]\n    env:\n      NODE: ${{ matrix.node }}\n    steps:\n      - uses: actions/setup-node@v6\n        with:\n          node-version: ${{ env.NODE }}\n";
        let document = parse_document(workflow).unwrap();
        let jobs = map_get(&document.contents, "jobs").unwrap();
        let job = jobs.map_entries().unwrap()[0].value.clone();
        let matrix = expand_matrix(&document, &job).unwrap();
        let scope = InputScope {
            document: &document,
            matrix: Some(matrix),
            env: vec![
                map_get(&job, "env").cloned(),
                map_get(&document.contents, "env").cloned(),
            ],
        };
        let with = map_get(&job, "steps").unwrap().seq_items().unwrap()[0].clone();
        let node = with
            .map_entries()
            .unwrap()
            .iter()
            .find(|entry| key_text(&entry.key) == "with")
            .map(|entry| map_get(&entry.value, "node-version").unwrap().clone())
            .unwrap();
        let resolved = resolve_input(&scope, &node);
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].value, "16");
        assert_eq!(resolved[0].line, 7);

        let dynamic = parse_document(&workflow_matrix(
            "        include: ${{ fromJSON(inputs.more) }}\n",
        ))
        .unwrap();
        let jobs = map_get(&dynamic.contents, "jobs").unwrap();
        let job = jobs.map_entries().unwrap()[0].value.clone();
        let matrix = expand_matrix(&dynamic, &job).unwrap();
        assert!(matrix.dynamic);
    }

    #[test]
    fn matrix_note_matches_the_summary_format() {
        assert_eq!(matrix_note(None), "");
        assert_eq!(matrix_note(Some(&[])), "");
        assert_eq!(matrix_note(Some(&["a=1".to_owned()])), " (matrix: a=1)");
        assert_eq!(
            matrix_note(Some(&[
                "a".to_owned(),
                "b".to_owned(),
                "c".to_owned(),
                "d".to_owned(),
                "e".to_owned()
            ])),
            " (matrix: a; b; c; and 2 more)"
        );
    }
}
