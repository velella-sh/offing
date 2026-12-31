//! Port of `src/version-files/mise.ts`.

use crate::port::detectors::rust::toml_lines::read_toml_lines;
use crate::port::required::CoreResult;
use crate::types::{DetectorUnclassifiedReference, SourceLocation};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::sync::LazyLock;

pub const MISE_FILES: [&str; 2] = ["mise.toml", ".mise.toml"];
pub static MISE_FILE_NAMES: LazyLock<HashSet<&'static str>> =
    LazyLock::new(|| MISE_FILES.into_iter().collect());

fn tool_purl(tool: &str) -> Option<&'static str> {
    match tool {
        "java" => Some("pkg:generic/java"),
        "node" => Some("pkg:generic/nodejs"),
        "nodejs" => Some("pkg:generic/nodejs"),
        "python" => Some("pkg:generic/python"),
        "ruby" => Some("pkg:generic/ruby"),
        "php" => Some("pkg:generic/php"),
        "elixir" => Some("pkg:generic/elixir"),
        "erlang" => Some("pkg:generic/erlang"),
        "deno" => Some("pkg:generic/deno"),
        "bun" => Some("pkg:generic/bun"),
        "terraform" => Some("pkg:generic/terraform"),
        _ => None,
    }
}

fn number_value(number: f64) -> Value {
    if number.is_finite() && number.fract() == 0.0 {
        if number >= 0.0 && number <= u64::MAX as f64 {
            return Value::from(number as u64);
        }
        if number >= i64::MIN as f64 && number <= i64::MAX as f64 {
            return Value::from(number as i64);
        }
    }
    serde_json::Number::from_f64(number)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

/// ```typescript
/// versionOf(value: unknown): string | undefined
/// ```
pub fn version_of(value: &Value) -> CoreResult<Option<String>> {
    match value {
        Value::String(text) => Ok(Some(text.clone())),
        Value::Object(map) => Ok(match map.get("version") {
            Some(Value::String(text)) => Some(text.clone()),
            _ => None,
        }),
        _ => Ok(None),
    }
}

/// ```typescript
/// pinsForTool(raw: unknown, tool: string, line: number): MisePin[]
/// ```
pub fn pins_for_tool(raw: &Value, tool: &str, line: f64) -> CoreResult<Vec<Value>> {
    let Some(purl) = tool_purl(tool) else {
        return Ok(Vec::new());
    };
    let items: Vec<&Value> = match raw {
        Value::Array(items) => items.iter().collect(),
        other => vec![other],
    };
    let mut pins = Vec::new();
    for item in items {
        let Some(value) = version_of(item)? else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let mut map = Map::new();
        map.insert("tool".to_owned(), Value::String(tool.to_owned()));
        map.insert("purl".to_owned(), Value::String(purl.to_owned()));
        map.insert("value".to_owned(), Value::String(value));
        map.insert("line".to_owned(), number_value(line));
        pins.push(Value::Object(map));
    }
    Ok(pins)
}

fn first_key_of_line(line: &str) -> Result<Option<String>, ()> {
    let mut parser = TomlParser::new(line);
    let document = parser.parse_document()?;
    let Value::Object(map) = document else {
        return Ok(None);
    };
    Ok(map.into_iter().next().map(|(key, _)| key))
}

/// ```typescript
/// parseMisePins(contents: string): MisePin[]
/// ```
pub fn parse_mise_pins(contents: &str) -> CoreResult<Vec<Value>> {
    let Some(lines) = read_toml_lines(contents)? else {
        return Ok(Vec::new());
    };
    let document = match TomlParser::new(contents).parse_document() {
        Ok(document) => document,
        Err(()) => return Ok(Vec::new()),
    };
    let Some(Value::Object(tools)) = document.get("tools").cloned() else {
        return Ok(Vec::new());
    };
    let mut pins = Vec::new();
    for line_entry in lines {
        let Some(key) = line_entry.get("key").and_then(Value::as_str) else {
            continue;
        };
        let Some(table) = line_entry.get("table").and_then(Value::as_str) else {
            continue;
        };
        if !matches!(table, "tools" | "\"tools\"" | "'tools'") {
            continue;
        }
        let tool = if key.starts_with('"') || key.starts_with('\'') {
            match first_key_of_line(&format!("{key} = 0")) {
                Ok(Some(tool)) => tool,
                Ok(None) => continue,
                Err(()) => return Ok(Vec::new()),
            }
        } else {
            key.to_owned()
        };
        let Some(raw) = tools.get(&tool) else {
            continue;
        };
        let line = line_entry
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        pins.extend(pins_for_tool(raw, &tool, line)?);
    }
    Ok(pins)
}

/// ```typescript
/// noVersionData(path: string, line: number, component: string, reference: string): DetectorUnclassifiedReference
/// ```
pub fn no_version_data(
    path: &str,
    line: f64,
    component: &str,
    reference: &str,
) -> CoreResult<DetectorUnclassifiedReference> {
    Ok(DetectorUnclassifiedReference {
        component: component.to_owned(),
        reference: reference.to_owned(),
        reason: "no-data: this version declaration cannot be resolved offline".to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(line),
            column: None,
            json_pointer: None,
        },
    })
}

/// ```typescript
/// miseDeclarations<T>(path: string, contents: string, parsers: ReadonlyMap<string, (pin: MisePin) => T[]>, unclassified: DetectorUnclassifiedReference[]): T[]
/// ```
///
/// `parsers` is a JSON object mapping a PURL to the declaration array its parser returns.
/// `unclassified` is mutable because the baseline appends to the caller's array.
pub fn mise_declarations(
    path: &str,
    contents: &str,
    parsers: &Value,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Value>> {
    let mut declarations = Vec::new();
    for pin in parse_mise_pins(contents)? {
        let Some(purl) = pin.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Some(parser) = parsers.get(purl) else {
            continue;
        };
        if parser.is_null() {
            continue;
        }
        let parsed: Vec<Value> = match parser {
            Value::Array(items) => items.clone(),
            _ => Vec::new(),
        };
        if parsed.is_empty() {
            let line = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            let value = pin.get("value").and_then(Value::as_str).unwrap_or("");
            unclassified.push(no_version_data(path, line, purl, value)?);
        }
        declarations.extend(parsed);
    }
    Ok(declarations)
}

fn is_digits(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit)
}

fn parse_two_digits(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 2 || !is_digits(bytes) {
        return None;
    }
    Some(u32::from(bytes[0] - b'0') * 10 + u32::from(bytes[1] - b'0'))
}

fn has_date_prefix(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() >= 10
        && is_digits(&bytes[0..4])
        && bytes[4] == b'-'
        && is_digits(&bytes[5..7])
        && bytes[7] == b'-'
        && is_digits(&bytes[8..10])
}

// The locked smol-toml parser validates dates through legacy JS Date: month and day must be in
// range, while days past the month's length roll over.
fn valid_toml_date(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() != 10 || !has_date_prefix(token) {
        return false;
    }
    let month = parse_two_digits(&bytes[5..7]);
    let day = parse_two_digits(&bytes[8..10]);
    matches!(month, Some(1..=12)) && matches!(day, Some(1..=31))
}

fn valid_toml_time_core(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() < 5 || bytes[2] != b':' {
        return false;
    }
    let Some(hour) = parse_two_digits(&bytes[0..2]) else {
        return false;
    };
    let Some(minute) = parse_two_digits(&bytes[3..5]) else {
        return false;
    };
    if hour > 23 || minute > 59 {
        return false;
    }
    let mut index = 5;
    if index == bytes.len() {
        return true;
    }
    if bytes[index] != b':' || bytes.len() < index + 3 {
        return false;
    }
    let Some(second) = parse_two_digits(&bytes[index + 1..index + 3]) else {
        return false;
    };
    if second > 59 {
        return false;
    }
    index += 3;
    if index == bytes.len() {
        return true;
    }
    if bytes[index] != b'.' {
        return false;
    }
    let fraction = &bytes[index + 1..];
    !fraction.is_empty() && is_digits(fraction)
}

fn valid_toml_time_with_offset(token: &str) -> bool {
    if let Some(index) = token.find(['+', '-']) {
        let main = &token[..index];
        let offset = &token[index..];
        if !valid_toml_time_core(main) || offset.len() != 6 || offset.as_bytes()[3] != b':' {
            return false;
        }
        let bytes = offset.as_bytes();
        let Some(offset_hour) = parse_two_digits(&bytes[1..3]) else {
            return false;
        };
        let Some(offset_minute) = parse_two_digits(&bytes[4..6]) else {
            return false;
        };
        return offset_hour <= 23 && offset_minute <= 59;
    }
    let main = if token
        .as_bytes()
        .last()
        .is_some_and(|byte| matches!(byte, b'Z' | b'z'))
    {
        &token[..token.len() - 1]
    } else {
        token
    };
    valid_toml_time_core(main)
}

// ---------------------------------------------------------------------------
// Minimal TOML subset parser for the `[tools]` table used by `parseMisePins`.
// ---------------------------------------------------------------------------

struct TomlParser {
    chars: Vec<char>,
    position: usize,
}

type TomlResult<T> = Result<T, ()>;

impl TomlParser {
    fn new(text: &str) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        Self {
            chars: text.chars().collect(),
            position: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.position + offset).copied()
    }

    fn next(&mut self) -> Option<char> {
        let character = self.peek();
        if character.is_some() {
            self.position += 1;
        }
        character
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.position += 1;
        }
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some('#') {
            while let Some(character) = self.peek() {
                if matches!(character, '\n' | '\r') {
                    break;
                }
                self.position += 1;
            }
        }
    }

    fn skip_ws_newlines_comments(&mut self) {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\r' | '\n') => self.position += 1,
                Some('#') => self.skip_comment(),
                _ => break,
            }
        }
    }

    fn consume_line_end(&mut self) -> TomlResult<()> {
        self.skip_spaces();
        self.skip_comment();
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.position += 1;
                Ok(())
            }
            Some('\r') => {
                self.position += 1;
                if self.peek() == Some('\n') {
                    self.position += 1;
                }
                Ok(())
            }
            _ => Err(()),
        }
    }

    fn parse_document(&mut self) -> TomlResult<Value> {
        let mut root = Value::Object(Map::new());
        let mut current_path: Vec<String> = Vec::new();
        let mut defined_tables: HashSet<Vec<String>> = HashSet::new();
        loop {
            self.skip_ws_newlines_comments();
            if self.position >= self.chars.len() {
                break;
            }
            if self.peek() == Some('[') {
                self.next();
                let array = if self.peek() == Some('[') {
                    self.next();
                    true
                } else {
                    false
                };
                let path = self.parse_key_path()?;
                self.skip_spaces();
                if self.next() != Some(']') {
                    return Err(());
                }
                if array && self.next() != Some(']') {
                    return Err(());
                }
                self.consume_line_end()?;
                if array {
                    defined_tables.retain(|defined| !defined.starts_with(&path));
                } else if !defined_tables.insert(path.clone()) {
                    return Err(());
                }
                define_table(&mut root, &path, array)?;
                current_path = path;
            } else {
                let key_path = self.parse_key_path()?;
                self.skip_spaces();
                if self.next() != Some('=') {
                    return Err(());
                }
                self.skip_spaces();
                let value = self.parse_value(0)?;
                self.consume_line_end()?;
                insert_value_at(&mut root, &current_path, &key_path, value)?;
            }
        }
        Ok(root)
    }

    fn parse_key_path(&mut self) -> TomlResult<Vec<String>> {
        let mut segments = Vec::new();
        loop {
            self.skip_spaces();
            segments.push(self.parse_key_segment()?);
            self.skip_spaces();
            if self.peek() == Some('.') {
                self.next();
            } else {
                break;
            }
        }
        Ok(segments)
    }

    fn parse_key_segment(&mut self) -> TomlResult<String> {
        match self.peek() {
            Some('"') => self.parse_basic_string(),
            Some('\'') => self.parse_literal_string(),
            Some(character)
                if character.is_ascii_alphanumeric() || character == '_' || character == '-' =>
            {
                let mut key = String::new();
                while let Some(character) = self.peek() {
                    if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
                        key.push(character);
                        self.position += 1;
                    } else {
                        break;
                    }
                }
                Ok(key)
            }
            _ => Err(()),
        }
    }

    fn parse_basic_string(&mut self) -> TomlResult<String> {
        if self.next() != Some('"') {
            return Err(());
        }
        let mut output = String::new();
        loop {
            match self.next() {
                None | Some('\n') | Some('\r') => return Err(()),
                Some('"') => return Ok(output),
                Some('\\') => {
                    let escaped = self.next().ok_or(())?;
                    output.push_str(&self.decode_escape(escaped)?);
                }
                Some(character) => {
                    if character < '\u{20}' && character != '\t' {
                        return Err(());
                    }
                    output.push(character);
                }
            }
        }
    }

    fn parse_literal_string(&mut self) -> TomlResult<String> {
        if self.next() != Some('\'') {
            return Err(());
        }
        let mut output = String::new();
        loop {
            match self.next() {
                None | Some('\n') | Some('\r') => return Err(()),
                Some('\'') => return Ok(output),
                Some(character) => {
                    if character < '\u{20}' && character != '\t' {
                        return Err(());
                    }
                    output.push(character);
                }
            }
        }
    }

    fn parse_multiline_basic(&mut self) -> TomlResult<String> {
        self.position += 3;
        if self.peek() == Some('\n') {
            self.next();
        } else if self.peek() == Some('\r') && self.peek_at(1) == Some('\n') {
            self.position += 2;
        }
        let mut output = String::new();
        loop {
            if self.peek() == Some('"')
                && self.peek_at(1) == Some('"')
                && self.peek_at(2) == Some('"')
            {
                self.position += 3;
                return Ok(output);
            }
            match self.next().ok_or(())? {
                '\\' => {
                    let next = self.next().ok_or(())?;
                    if next == '\n' || next == '\r' {
                        if next == '\r' && self.peek() == Some('\n') {
                            self.next();
                        }
                        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
                            self.next();
                        }
                    } else {
                        output.push_str(&self.decode_escape(next)?);
                    }
                }
                character => output.push(character),
            }
        }
    }

    fn parse_multiline_literal(&mut self) -> TomlResult<String> {
        self.position += 3;
        if self.peek() == Some('\n') {
            self.next();
        } else if self.peek() == Some('\r') && self.peek_at(1) == Some('\n') {
            self.position += 2;
        }
        let mut output = String::new();
        loop {
            if self.peek() == Some('\'')
                && self.peek_at(1) == Some('\'')
                && self.peek_at(2) == Some('\'')
            {
                self.position += 3;
                return Ok(output);
            }
            output.push(self.next().ok_or(())?);
        }
    }

    fn decode_escape(&mut self, escaped: char) -> TomlResult<String> {
        let simple = match escaped {
            'b' => Some('\u{8}'),
            't' => Some('\t'),
            'n' => Some('\n'),
            'f' => Some('\u{c}'),
            'r' => Some('\r'),
            '"' => Some('"'),
            '\\' => Some('\\'),
            _ => None,
        };
        if let Some(character) = simple {
            return Ok(character.to_string());
        }
        let digits = match escaped {
            'u' => 4,
            'U' => 8,
            _ => return Err(()),
        };
        let mut value = 0u32;
        for _ in 0..digits {
            let digit = self.next().ok_or(())?.to_digit(16).ok_or(())?;
            value = value * 16 + digit;
        }
        let character = char::from_u32(value).ok_or(())?;
        Ok(character.to_string())
    }

    fn parse_value(&mut self, depth: usize) -> TomlResult<Value> {
        if depth > 32 {
            return Err(());
        }
        self.skip_spaces();
        match self.peek() {
            Some('"') => {
                if self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"') {
                    Ok(Value::String(self.parse_multiline_basic()?))
                } else {
                    Ok(Value::String(self.parse_basic_string()?))
                }
            }
            Some('\'') => {
                if self.peek_at(1) == Some('\'') && self.peek_at(2) == Some('\'') {
                    Ok(Value::String(self.parse_multiline_literal()?))
                } else {
                    Ok(Value::String(self.parse_literal_string()?))
                }
            }
            Some('[') => self.parse_array(depth + 1),
            Some('{') => self.parse_inline_table(depth + 1),
            Some(_) => self.parse_scalar(),
            None => Err(()),
        }
    }

    fn parse_scalar(&mut self) -> TomlResult<Value> {
        let start = self.position;
        while let Some(character) = self.peek() {
            if matches!(character, ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}' | '#') {
                break;
            }
            self.position += 1;
        }
        if self.position == start {
            return Err(());
        }
        let token: String = self.chars[start..self.position].iter().collect();
        let bytes = token.as_bytes();
        if has_date_prefix(&token) {
            if !valid_toml_date(&token[..10]) {
                return Err(());
            }
            if bytes.len() == 10 {
                if self.peek() == Some(' ')
                    && self
                        .peek_at(1)
                        .is_some_and(|character| character.is_ascii_digit())
                {
                    self.position += 1;
                    let time_start = self.position;
                    while let Some(character) = self.peek() {
                        if matches!(character, ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}' | '#') {
                            break;
                        }
                        self.position += 1;
                    }
                    let time: String = self.chars[time_start..self.position].iter().collect();
                    if valid_toml_time_with_offset(&time) {
                        return Ok(Value::Null);
                    }
                    return Err(());
                }
                return Ok(Value::Null);
            }
            if matches!(bytes[10], b'T' | b't') && valid_toml_time_with_offset(&token[11..]) {
                return Ok(Value::Null);
            }
            return Err(());
        }
        let starts_with_digit = bytes.first().is_some_and(u8::is_ascii_digit);
        if token.contains(':') {
            if starts_with_digit && valid_toml_time_core(&token) {
                return Ok(Value::Null);
            }
            return Err(());
        }
        if starts_with_digit && token.contains(['T', 't']) {
            return Err(());
        }
        if bytes.iter().enumerate().any(|(index, byte)| {
            *byte == b'-' && index > 0 && !matches!(bytes[index - 1], b'e' | b'E')
        }) {
            return Err(());
        }
        match token.as_str() {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            "inf" | "+inf" | "-inf" | "nan" | "+nan" | "-nan" => Ok(Value::Null),
            _ => {
                let looks_numeric = token.chars().next().is_some_and(|character| {
                    character.is_ascii_digit() || character == '+' || character == '-'
                });
                let allowed = token.chars().all(|character| {
                    character.is_ascii_digit()
                        || matches!(
                            character,
                            'a'..='f'
                                | 'A'..='F'
                                | 'x'
                                | 'X'
                                | 'o'
                                | 'O'
                                | '.'
                                | '_'
                                | '+'
                                | '-'
                        )
                });
                if looks_numeric && allowed {
                    Ok(Value::Null)
                } else {
                    Err(())
                }
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> TomlResult<Value> {
        if self.next() != Some('[') {
            return Err(());
        }
        let mut items = Vec::new();
        loop {
            self.skip_ws_newlines_comments();
            if self.peek() == Some(']') {
                self.next();
                return Ok(Value::Array(items));
            }
            if self.position >= self.chars.len() {
                return Err(());
            }
            items.push(self.parse_value(depth)?);
            self.skip_ws_newlines_comments();
            match self.peek() {
                Some(',') => {
                    self.next();
                }
                Some(']') => {
                    self.next();
                    return Ok(Value::Array(items));
                }
                _ => return Err(()),
            }
        }
    }

    fn parse_inline_table(&mut self, depth: usize) -> TomlResult<Value> {
        if self.next() != Some('{') {
            return Err(());
        }
        let mut map = Map::new();
        loop {
            self.skip_spaces();
            if self.peek() == Some('}') {
                self.next();
                return Ok(Value::Object(map));
            }
            let key_path = self.parse_key_path()?;
            self.skip_spaces();
            if self.next() != Some('=') {
                return Err(());
            }
            self.skip_spaces();
            let value = self.parse_value(depth)?;
            insert_into_map(&mut map, &key_path, value)?;
            self.skip_spaces();
            match self.peek() {
                Some(',') => {
                    self.next();
                }
                Some('}') => {
                    self.next();
                    return Ok(Value::Object(map));
                }
                _ => return Err(()),
            }
        }
    }
}

fn navigate<'a>(
    mut node: &'a mut Value,
    segments: &[String],
) -> TomlResult<&'a mut Map<String, Value>> {
    for segment in segments {
        let map = match node {
            Value::Object(map) => map,
            Value::Array(items) => match items.last_mut() {
                Some(Value::Object(map)) => map,
                _ => return Err(()),
            },
            _ => return Err(()),
        };
        node = map
            .entry(segment.clone())
            .or_insert_with(|| Value::Object(Map::new()));
    }
    match node {
        Value::Object(map) => Ok(map),
        Value::Array(items) => match items.last_mut() {
            Some(Value::Object(map)) => Ok(map),
            _ => Err(()),
        },
        _ => Err(()),
    }
}

fn define_table(root: &mut Value, path: &[String], array: bool) -> TomlResult<()> {
    let Some((last, parents)) = path.split_last() else {
        return Err(());
    };
    if array {
        let parent = navigate(root, parents)?;
        let entry = parent
            .entry(last.clone())
            .or_insert_with(|| Value::Array(Vec::new()));
        match entry {
            Value::Array(items) => {
                items.push(Value::Object(Map::new()));
                Ok(())
            }
            _ => Err(()),
        }
    } else {
        let parent = navigate(root, parents)?;
        match parent.entry(last.clone()) {
            serde_json::map::Entry::Occupied(mut entry) => match entry.get_mut() {
                Value::Object(_) => Ok(()),
                _ => Err(()),
            },
            serde_json::map::Entry::Vacant(entry) => {
                entry.insert(Value::Object(Map::new()));
                Ok(())
            }
        }
    }
}

fn insert_into_map(
    map: &mut Map<String, Value>,
    key_path: &[String],
    value: Value,
) -> TomlResult<()> {
    if key_path.is_empty() {
        return Err(());
    }
    let mut current = map;
    for segment in &key_path[..key_path.len() - 1] {
        let entry = current
            .entry(segment.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        current = match entry {
            Value::Object(inner) => inner,
            _ => return Err(()),
        };
    }
    let last = &key_path[key_path.len() - 1];
    if current.contains_key(last) {
        return Err(());
    }
    current.insert(last.clone(), value);
    Ok(())
}

fn insert_value_at(
    root: &mut Value,
    table_path: &[String],
    key_path: &[String],
    value: Value,
) -> TomlResult<()> {
    if key_path.is_empty() {
        return Err(());
    }
    let table = navigate(root, table_path)?;
    insert_into_map(table, key_path, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_reviewed_mise_fixture_pin() {
        let contents = include_str!("../../../../../tests/fixtures/version-files/mise/mise.toml");
        assert_eq!(
            parse_mise_pins(contents).unwrap(),
            vec![json!({
                "tool": "node",
                "purl": "pkg:generic/nodejs",
                "value": "24",
                "line": 35,
            })]
        );
        let dot = include_str!("../../../../../tests/fixtures/version-files/dot-mise/.mise.toml");
        assert!(parse_mise_pins(dot).unwrap().is_empty());
    }

    #[test]
    fn reads_quoted_keys_multiple_versions_and_inline_options() {
        let contents = [
            "[env]",
            "node = \"not a tool\"",
            "[\"tools\"]",
            "'nodejs' = [",
            "  \"18.20.8\",",
            "  { version = \"20.18.0\", option = \"value # with hash\" },",
            "]",
            "\"npm:node\" = \"16\"",
            "[tasks.check]",
            "node = \"16\"",
        ]
        .join("\n");
        assert_eq!(
            parse_mise_pins(&contents).unwrap(),
            vec![
                json!({"tool": "nodejs", "purl": "pkg:generic/nodejs", "value": "18.20.8", "line": 4}),
                json!({"tool": "nodejs", "purl": "pkg:generic/nodejs", "value": "20.18.0", "line": 4}),
            ]
        );
        assert!(parse_mise_pins("[tools]\nnode = 18\n").unwrap().is_empty());
        assert!(parse_mise_pins("[tools]\nnode = [").unwrap().is_empty());
        assert!(parse_mise_pins("tools = [\"node\"]").unwrap().is_empty());
        assert_eq!(
            parse_mise_pins("published = 1979-05-27 07:32:00\n[tools]\nnode = \"20\"\n").unwrap(),
            vec![json!({
                "tool": "node",
                "purl": "pkg:generic/nodejs",
                "value": "20",
                "line": 3,
            })]
        );
        assert!(
            parse_mise_pins("[tools]\nnode = \"20\"\n[tools]\npython = \"3.12\"\n")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            parse_mise_pins(
                "[tools]\nnode = \"20\"\n[[tasks]]\n[tasks.options]\nflag = true\n[[tasks]]\n[tasks.options]\nflag = false\n"
            )
            .unwrap(),
            vec![json!({
                "tool": "node",
                "purl": "pkg:generic/nodejs",
                "value": "20",
                "line": 2,
            })]
        );
        assert!(
            parse_mise_pins("published = 1979-05-27 07:32oops\n[tools]\nnode = \"20\"\n")
                .unwrap()
                .is_empty()
        );
        assert!(
            parse_mise_pins("published = 1979-13-27\n[tools]\nnode = \"20\"\n")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn matches_locked_parser_date_time_and_table_acceptance() {
        let pin = json!({
            "tool": "node",
            "purl": "pkg:generic/nodejs",
            "value": "20",
            "line": 3,
        });
        for accepted in [
            "published = 1979-02-29\n[tools]\nnode = \"20\"\n",
            "published = 1979-04-31\n[tools]\nnode = \"20\"\n",
            "published = 1979-05-27T07:32\n[tools]\nnode = \"20\"\n",
            "published = 1979-05-27 07:32:00.999Z\n[tools]\nnode = \"20\"\n",
            "published = 07:32:00\n[tools]\nnode = \"20\"\n",
        ] {
            assert_eq!(parse_mise_pins(accepted).unwrap(), vec![pin.clone()]);
        }
        for rejected in [
            "published = 07:32:00Z\n[tools]\nnode = \"20\"\n",
            "published = 07:32.5\n[tools]\nnode = \"20\"\n",
            "published = 1979-13-27\n[tools]\nnode = \"20\"\n",
            "published = 1979-01-32\n[tools]\nnode = \"20\"\n",
            "published = 1979-05-27  07:32:00\n[tools]\nnode = \"20\"\n",
            "[tools]\nnode = \"20\"\n[[tasks]]\n[tasks]\n",
        ] {
            assert!(
                parse_mise_pins(rejected).unwrap().is_empty(),
                "expected rejection for {rejected:?}"
            );
        }
    }

    #[test]
    fn reads_consumer_fixture_tools_with_literals() {
        let contents =
            include_str!("../../../../../tests/fixtures/version-files/consumer/mise.toml");
        let pins = parse_mise_pins(contents).unwrap();
        let values: Vec<(&str, &str, u64)> = pins
            .iter()
            .map(|pin| {
                (
                    pin["tool"].as_str().unwrap(),
                    pin["value"].as_str().unwrap(),
                    pin["line"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            values,
            vec![
                ("node", "18.20.8", 2),
                ("node", "lts", 2),
                ("python", "3.8.20", 3),
                ("ruby", "3.2.2", 4),
                ("php", "7.4.33", 5),
                ("elixir", "1.14.5-otp-25", 6),
                ("erlang", "25.3.2", 7),
                ("deno", "1.46.3", 8),
                ("bun", "1.0.29", 9),
                ("terraform", "1.5.2", 10),
            ]
        );
    }

    #[test]
    fn version_of_reads_strings_and_version_options() {
        assert_eq!(version_of(&json!("18")).unwrap(), Some("18".to_owned()));
        assert_eq!(
            version_of(&json!({"version": "20", "option": true})).unwrap(),
            Some("20".to_owned())
        );
        assert_eq!(version_of(&json!({"version": 20})).unwrap(), None);
        assert_eq!(version_of(&json!(["20"])).unwrap(), None);
        assert_eq!(version_of(&json!(20)).unwrap(), None);
    }

    #[test]
    fn pins_for_tool_filters_unknown_tools_and_empty_versions() {
        assert_eq!(
            pins_for_tool(&json!("24"), "node", 2.0).unwrap(),
            vec![json!({"tool": "node", "purl": "pkg:generic/nodejs", "value": "24", "line": 2})]
        );
        assert!(
            pins_for_tool(&json!("24"), "unknown", 2.0)
                .unwrap()
                .is_empty()
        );
        assert!(pins_for_tool(&json!([""]), "node", 2.0).unwrap().is_empty());
    }

    #[test]
    fn no_version_data_and_mise_declarations_record_unclassified() {
        let reference = no_version_data("mise.toml", 2.0, "pkg:generic/nodejs", "lts").unwrap();
        assert_eq!(reference.component, "pkg:generic/nodejs");
        assert_eq!(reference.reference, "lts");
        assert_eq!(
            reference.reason,
            "no-data: this version declaration cannot be resolved offline"
        );
        assert_eq!(reference.location.path, "mise.toml");
        assert_eq!(reference.location.line, Some(2.0));

        let contents = "[tools]\nnode = [\"18\", \"lts\"]\n";
        let mut unclassified = Vec::new();
        let declarations = mise_declarations(
            "mise.toml",
            contents,
            &json!({"pkg:generic/nodejs": [{"kind": "node"}]}),
            &mut unclassified,
        )
        .unwrap();
        assert_eq!(declarations.len(), 2);
        assert!(unclassified.is_empty());

        let mut unparsed = Vec::new();
        let declarations = mise_declarations(
            "mise.toml",
            contents,
            &json!({"pkg:generic/nodejs": []}),
            &mut unparsed,
        )
        .unwrap();
        assert!(declarations.is_empty());
        assert_eq!(unparsed.len(), 2);

        let empty_parsers = json!({});
        let mut skipped = Vec::new();
        assert!(
            mise_declarations("mise.toml", contents, &empty_parsers, &mut skipped)
                .unwrap()
                .is_empty()
        );
        assert!(skipped.is_empty());
    }
}
