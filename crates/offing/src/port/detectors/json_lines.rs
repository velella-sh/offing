//! Port of `src/detectors/json-lines.ts`.

use crate::port::required::{CoreResult, JsError};
use serde_json::{Map, Value, json};
use std::cell::RefCell;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_DEPTH: usize = 64;

/// The JSON node shape is kept as `serde_json::Value` to match the scaffold contract.
pub type JsonNode = Value;
pub type JsonMember = Value;

#[derive(Debug)]
struct Malformed;

struct JsonReader {
    text: Vec<char>,
    allow_comments: bool,
    position: usize,
    line: usize,
}

fn object_from(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

fn line_value(line: usize) -> Value {
    Value::from(line as u64)
}

fn node_object(line: usize, members: Vec<Value>) -> Value {
    object_from(vec![
        ("kind", json!("object")),
        ("line", line_value(line)),
        ("members", Value::Array(members)),
    ])
}

fn node_array(line: usize, items: Vec<Value>) -> Value {
    object_from(vec![
        ("kind", json!("array")),
        ("line", line_value(line)),
        ("items", Value::Array(items)),
    ])
}

fn node_string(line: usize, value: String) -> Value {
    object_from(vec![
        ("kind", json!("string")),
        ("line", line_value(line)),
        ("value", Value::String(value)),
    ])
}

fn node_boolean(line: usize, value: bool) -> Value {
    object_from(vec![
        ("kind", json!("boolean")),
        ("line", line_value(line)),
        ("value", Value::Bool(value)),
    ])
}

fn node_other(line: usize, raw: String) -> Value {
    object_from(vec![
        ("kind", json!("other")),
        ("line", line_value(line)),
        ("raw", Value::String(raw)),
    ])
}

fn member_value(key: String, key_line: usize, value: Value) -> Value {
    object_from(vec![
        ("key", Value::String(key)),
        ("keyLine", line_value(key_line)),
        ("value", value),
    ])
}

impl JsonReader {
    fn new(text: &str, allow_comments: bool) -> Self {
        Self {
            text: text.chars().collect(),
            allow_comments,
            position: 0,
            line: 1,
        }
    }

    fn char_at(&self, index: usize) -> Option<char> {
        self.text.get(index).copied()
    }

    fn fail<T>(&self) -> Result<T, Malformed> {
        Err(Malformed)
    }

    fn read_document(&mut self) -> Result<Option<Value>, Malformed> {
        let root = self.read_value(0)?;
        self.skip()?;
        Ok(if self.position == self.text.len() {
            Some(root)
        } else {
            None
        })
    }

    fn skip(&mut self) -> Result<(), Malformed> {
        while self.skip_one()? {}
        Ok(())
    }

    fn skip_one(&mut self) -> Result<bool, Malformed> {
        match self.char_at(self.position) {
            Some('\n') => {
                self.line += 1;
                self.position += 1;
                Ok(true)
            }
            Some(' ' | '\t' | '\r') => {
                self.position += 1;
                Ok(true)
            }
            Some('/') if self.allow_comments => match self.char_at(self.position + 1) {
                Some('/') => self.skip_line_comment(),
                Some('*') => self.skip_block_comment(),
                _ => Ok(false),
            },
            _ => Ok(false),
        }
    }

    fn skip_line_comment(&mut self) -> Result<bool, Malformed> {
        while self.position < self.text.len() && self.char_at(self.position) != Some('\n') {
            self.position += 1;
        }
        Ok(true)
    }

    fn skip_block_comment(&mut self) -> Result<bool, Malformed> {
        let start = self.position + 2;
        let mut end = start;
        let mut found = None;
        while end + 1 < self.text.len() {
            if self.text[end] == '*' && self.text[end + 1] == '/' {
                found = Some(end);
                break;
            }
            end += 1;
        }
        let Some(end) = found else {
            return self.fail();
        };
        for part in &self.text[self.position..end] {
            if *part == '\n' {
                self.line += 1;
            }
        }
        self.position = end + 2;
        Ok(true)
    }

    fn read_string(&mut self) -> Result<String, Malformed> {
        self.position += 1;
        let mut value = String::new();
        loop {
            let Some(character) = self.char_at(self.position) else {
                return self.fail();
            };
            if character == '\n' {
                return self.fail();
            }
            self.position += 1;
            if character == '"' {
                return Ok(value);
            }
            if character < ' ' {
                return self.fail();
            }
            if character == '\\' {
                value.push_str(&self.read_escape()?);
            } else {
                value.push(character);
            }
        }
    }

    fn read_escape(&mut self) -> Result<String, Malformed> {
        let escaped = self.char_at(self.position);
        self.position += 1;
        let Some(escaped) = escaped else {
            return self.fail();
        };
        let simple = match escaped {
            '"' => Some("\""),
            '\\' => Some("\\"),
            '/' => Some("/"),
            'b' => Some("\u{8}"),
            'f' => Some("\u{c}"),
            'n' => Some("\n"),
            'r' => Some("\r"),
            't' => Some("\t"),
            _ => None,
        };
        if let Some(simple) = simple {
            return Ok(simple.to_owned());
        }
        let digits: String = self
            .text
            .get(self.position..self.position + 4)
            .map(|slice| slice.iter().collect())
            .unwrap_or_default();
        if escaped != 'u'
            || digits.chars().count() != 4
            || !digits.chars().all(|c| c.is_ascii_hexdigit())
        {
            return self.fail();
        }
        self.position += 4;
        let code = u16::from_str_radix(&digits, 16).expect("four hex digits");
        if (0xD800..=0xDBFF).contains(&code) {
            if self.char_at(self.position) == Some('\\')
                && self.char_at(self.position + 1) == Some('u')
            {
                let low: String = self
                    .text
                    .get(self.position + 2..self.position + 6)
                    .map(|slice| slice.iter().collect())
                    .unwrap_or_default();
                if low.chars().count() == 4 && low.chars().all(|c| c.is_ascii_hexdigit()) {
                    let low = u16::from_str_radix(&low, 16).expect("four hex digits");
                    if (0xDC00..=0xDFFF).contains(&low) {
                        self.position += 6;
                        let scalar =
                            0x10000 + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                        return Ok(char::from_u32(scalar).unwrap_or('\u{FFFD}').to_string());
                    }
                }
            }
            // shortcut: baseline JSON.parse keeps a lone UTF-16 surrogate, which Rust `String`
            // cannot hold; this parser maps it to U+FFFD until strings represent lone surrogates.
            return Ok('\u{FFFD}'.to_string());
        }
        if (0xDC00..=0xDFFF).contains(&code) {
            return Ok('\u{FFFD}'.to_string());
        }
        Ok(char::from_u32(code as u32)
            .unwrap_or('\u{FFFD}')
            .to_string())
    }

    fn read_value(&mut self, depth: usize) -> Result<Value, Malformed> {
        if depth > MAXIMUM_DEPTH {
            return self.fail();
        }
        self.skip()?;
        let start = self.line;
        match self.char_at(self.position) {
            Some('"') => {
                let value = self.read_string()?;
                Ok(node_string(start, value))
            }
            Some('{') => self.read_object(start, depth),
            Some('[') => self.read_array(start, depth),
            _ => self.read_literal(start),
        }
    }

    fn next_or_close(&mut self, close: Option<char>) -> Result<bool, Malformed> {
        self.skip()?;
        let character = self.char_at(self.position);
        let Some(character) = character else {
            return self.fail();
        };
        if character != ',' && Some(character) != close {
            return self.fail();
        }
        self.position += 1;
        Ok(character == ',')
    }

    fn read_object(&mut self, start: usize, depth: usize) -> Result<Value, Malformed> {
        self.position += 1;
        let mut members = Vec::new();
        self.skip()?;
        if self.char_at(self.position) == Some('}') {
            self.position += 1;
            return Ok(node_object(start, members));
        }
        loop {
            members.push(self.read_member(depth)?);
            if !self.next_or_close(Some('}'))? {
                break;
            }
        }
        Ok(node_object(start, members))
    }

    fn read_member(&mut self, depth: usize) -> Result<Value, Malformed> {
        self.skip()?;
        if self.char_at(self.position) != Some('"') {
            return self.fail();
        }
        let key_line = self.line;
        let key = self.read_string()?;
        self.skip()?;
        if self.char_at(self.position) != Some(':') {
            return self.fail();
        }
        self.position += 1;
        let value = self.read_value(depth + 1)?;
        Ok(member_value(key, key_line, value))
    }

    fn read_array(&mut self, start: usize, depth: usize) -> Result<Value, Malformed> {
        self.position += 1;
        let mut items = Vec::new();
        self.skip()?;
        if self.char_at(self.position) == Some(']') {
            self.position += 1;
            return Ok(node_array(start, items));
        }
        loop {
            items.push(self.read_value(depth + 1)?);
            if !self.next_or_close(Some(']'))? {
                break;
            }
        }
        Ok(node_array(start, items))
    }

    fn read_literal(&mut self, start: usize) -> Result<Value, Malformed> {
        let end = (self.position + 64).min(self.text.len());
        let window: Vec<char> = self.text[self.position..end].to_vec();
        if window.is_empty() {
            return self.fail();
        }
        let window_text: String = window.iter().collect();
        for keyword in ["true", "false", "null"] {
            if window_text.starts_with(keyword) {
                self.position += keyword.chars().count();
                return Ok(match keyword {
                    "true" => node_boolean(start, true),
                    "false" => node_boolean(start, false),
                    _ => node_other(start, keyword.to_owned()),
                });
            }
        }
        let mut index = 0usize;
        if window.get(index) == Some(&'-') {
            index += 1;
        }
        match window.get(index) {
            Some('0') => index += 1,
            Some(character) if character.is_ascii_digit() && *character != '0' => {
                while window
                    .get(index)
                    .is_some_and(|character| character.is_ascii_digit())
                {
                    index += 1;
                }
            }
            _ => return self.fail(),
        }
        if window.get(index) == Some(&'.')
            && window
                .get(index + 1)
                .is_some_and(|character| character.is_ascii_digit())
        {
            index += 2;
            while window
                .get(index)
                .is_some_and(|character| character.is_ascii_digit())
            {
                index += 1;
            }
        }
        if matches!(window.get(index), Some('e' | 'E')) {
            let mut cursor = index + 1;
            if matches!(window.get(cursor), Some('+' | '-')) {
                cursor += 1;
            }
            if window
                .get(cursor)
                .is_some_and(|character| character.is_ascii_digit())
            {
                cursor += 1;
                while window
                    .get(cursor)
                    .is_some_and(|character| character.is_ascii_digit())
                {
                    cursor += 1;
                }
                index = cursor;
            }
        }
        self.position += index;
        let raw: String = window[..index].iter().collect();
        Ok(node_other(start, raw))
    }
}

thread_local! {
    static CURRENT_READER: RefCell<Option<JsonReader>> = const { RefCell::new(None) };
}

fn with_reader<T>(action: impl FnOnce(&mut JsonReader) -> Result<T, Malformed>) -> CoreResult<T> {
    CURRENT_READER.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(reader) = borrow.as_mut() else {
            return Err(JsError::error("JSON reader is not initialized"));
        };
        action(reader).map_err(|Malformed| JsError::error("malformed JSON"))
    })
}

fn depth_from_f64(depth: f64) -> usize {
    if depth.is_finite() && depth > 0.0 {
        depth as usize
    } else {
        0
    }
}

fn line_from_f64(line: f64) -> usize {
    if line.is_finite() && line > 0.0 {
        line as usize
    } else {
        0
    }
}

/// ```typescript
/// new JsonReader(text: string, allowComments: boolean)
/// ```
pub fn json_reader_new(text: &str, allow_comments: bool) -> CoreResult<Value> {
    let reader = JsonReader::new(text, allow_comments);
    CURRENT_READER.with(|cell| {
        *cell.borrow_mut() = Some(reader);
    });
    Ok(Value::Null)
}

/// ```typescript
/// readDocument(): JsonNode | undefined
/// ```
pub fn json_reader_read_document() -> CoreResult<Option<Value>> {
    with_reader(|reader| reader.read_document())
}

/// ```typescript
/// fail(): never
/// ```
pub fn json_reader_fail() -> CoreResult<Value> {
    Err(JsError::error("malformed JSON"))
}

/// ```typescript
/// skip(): void
/// ```
pub fn json_reader_skip() -> CoreResult<()> {
    with_reader(|reader| reader.skip())
}

/// ```typescript
/// skipOne(): boolean
/// ```
pub fn json_reader_skip_one() -> CoreResult<bool> {
    with_reader(|reader| reader.skip_one())
}

/// ```typescript
/// skipLineComment(): boolean
/// ```
pub fn json_reader_skip_line_comment() -> CoreResult<bool> {
    with_reader(|reader| reader.skip_line_comment())
}

/// ```typescript
/// skipBlockComment(): boolean
/// ```
pub fn json_reader_skip_block_comment() -> CoreResult<bool> {
    with_reader(|reader| reader.skip_block_comment())
}

/// ```typescript
/// readString(): string
/// ```
pub fn json_reader_read_string() -> CoreResult<String> {
    with_reader(|reader| reader.read_string())
}

/// ```typescript
/// readEscape(): string
/// ```
pub fn json_reader_read_escape() -> CoreResult<String> {
    with_reader(|reader| reader.read_escape())
}

/// ```typescript
/// readValue(depth: number): JsonNode
/// ```
pub fn json_reader_read_value(depth: f64) -> CoreResult<Value> {
    with_reader(|reader| reader.read_value(depth_from_f64(depth)))
}

/// ```typescript
/// nextOrClose(close: string): boolean
/// ```
pub fn json_reader_next_or_close(close: &str) -> CoreResult<bool> {
    with_reader(|reader| reader.next_or_close(close.chars().next()))
}

/// ```typescript
/// readObject(start: number, depth: number): JsonNode
/// ```
pub fn json_reader_read_object(start: f64, depth: f64) -> CoreResult<Value> {
    with_reader(|reader| reader.read_object(line_from_f64(start), depth_from_f64(depth)))
}

/// ```typescript
/// readMember(depth: number): JsonMember
/// ```
pub fn json_reader_read_member(depth: f64) -> CoreResult<Value> {
    with_reader(|reader| reader.read_member(depth_from_f64(depth)))
}

/// ```typescript
/// readArray(start: number, depth: number): JsonNode
/// ```
pub fn json_reader_read_array(start: f64, depth: f64) -> CoreResult<Value> {
    with_reader(|reader| reader.read_array(line_from_f64(start), depth_from_f64(depth)))
}

/// ```typescript
/// readLiteral(start: number): JsonNode
/// ```
pub fn json_reader_read_literal(start: f64) -> CoreResult<Value> {
    with_reader(|reader| reader.read_literal(line_from_f64(start)))
}

/// ```typescript
/// readJsonLines(contents: string, options: ReadJsonLinesOptions): JsonNode | undefined
/// ```
pub fn read_json_lines(contents: &str, options: &Value) -> CoreResult<Option<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(None);
    }
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let allow_comments = options
        .get("comments")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut reader = JsonReader::new(text, allow_comments);
    match reader.read_document() {
        Ok(root) => Ok(root),
        Err(Malformed) => Ok(None),
    }
}

/// ```typescript
/// member(node: JsonNode | undefined, key: string): JsonMember | undefined
/// ```
pub fn member(node: Option<&Value>, key: &str) -> CoreResult<Option<Value>> {
    let Some(node) = node else {
        return Ok(None);
    };
    if node.get("kind").and_then(Value::as_str) != Some("object") {
        return Ok(None);
    }
    let Some(members) = node.get("members").and_then(Value::as_array) else {
        return Ok(None);
    };
    for entry in members.iter().rev() {
        if entry.get("key").and_then(Value::as_str) == Some(key) {
            return Ok(Some(entry.clone()));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comments(enabled: bool) -> Value {
        json!({ "comments": enabled })
    }

    #[test]
    fn comments_option_accepts_and_rejects_comments() {
        let node = read_json_lines("// head\n{ /* mid */ \"a\": 1 }\n", &comments(true))
            .unwrap()
            .unwrap();
        assert_eq!(node.get("kind").and_then(Value::as_str), Some("object"));
        let a = member(Some(&node), "a").unwrap().unwrap();
        let value = a.get("value").unwrap();
        assert_eq!(value.get("kind").and_then(Value::as_str), Some("other"));
        assert_eq!(value.get("line"), Some(&json!(2)));

        assert!(
            read_json_lines("{ // c\n \"a\": 1 }", &comments(false))
                .unwrap()
                .is_none()
        );
        assert!(
            read_json_lines("{ /* c */ \"a\": 1 }", &comments(false))
                .unwrap()
                .is_none()
        );
        assert!(
            read_json_lines("{ /* unterminated \"a\": 1 }", &comments(true))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn comment_markers_inside_strings_are_not_comments() {
        let node = read_json_lines(
            "{ \"a\": \"// not a comment\", \"b\": \"/* also not */\" }",
            &comments(false),
        )
        .unwrap()
        .unwrap();
        let a = member(Some(&node), "a").unwrap().unwrap();
        assert_eq!(
            a.pointer("/value/value").and_then(Value::as_str),
            Some("// not a comment")
        );
        let b = member(Some(&node), "b").unwrap().unwrap();
        assert_eq!(
            b.pointer("/value/value").and_then(Value::as_str),
            Some("/* also not */")
        );
    }

    #[test]
    fn accepts_bom_and_reports_booleans_with_lines() {
        let node = read_json_lines("\u{feff}{\n  \"a\": true\n}\n", &comments(false))
            .unwrap()
            .unwrap();
        let a = member(Some(&node), "a").unwrap().unwrap();
        assert_eq!(
            a.pointer("/value/kind").and_then(Value::as_str),
            Some("boolean")
        );
        assert_eq!(
            a.pointer("/value/value").and_then(Value::as_bool),
            Some(true)
        );
        assert_eq!(a.pointer("/value/line"), Some(&json!(2)));

        let node = read_json_lines(
            "{\"a\": true, \"b\": false, \"c\": 1, \"d\": null}\n",
            &comments(false),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            member(Some(&node), "b")
                .unwrap()
                .unwrap()
                .pointer("/value/value"),
            Some(&json!(false))
        );
        for key in ["c", "d"] {
            assert_eq!(
                member(Some(&node), key)
                    .unwrap()
                    .unwrap()
                    .pointer("/value/kind")
                    .and_then(Value::as_str),
                Some("other")
            );
        }
    }

    #[test]
    fn duplicate_keys_last_one_wins() {
        let node = read_json_lines("{\"a\": 1, \"a\": 2}", &comments(false))
            .unwrap()
            .unwrap();
        let member = member(Some(&node), "a").unwrap().unwrap();
        assert_eq!(
            member.pointer("/value/raw").and_then(Value::as_str),
            Some("2")
        );
    }

    #[test]
    fn bounds_input_size_and_depth() {
        let over = "x".repeat(MAXIMUM_INPUT_BYTES + 1);
        assert!(read_json_lines(&over, &comments(false)).unwrap().is_none());
        let mut nested = String::from("\"x\"");
        for _ in 0..65 {
            nested = format!("[{nested}]");
        }
        assert!(
            read_json_lines(&nested, &comments(false))
                .unwrap()
                .is_none()
        );
        let mut nested = String::from("\"x\"");
        for _ in 0..64 {
            nested = format!("[{nested}]");
        }
        assert_eq!(
            read_json_lines(&nested, &comments(false))
                .unwrap()
                .unwrap()
                .get("kind")
                .and_then(Value::as_str),
            Some("array")
        );
    }

    #[test]
    fn reads_crlf_and_escapes() {
        let node = read_json_lines("{\r\n \"a\": \"\\u00e9\\n\\\"\"\r\n}\r\n", &comments(false))
            .unwrap()
            .unwrap();
        let a = member(Some(&node), "a").unwrap().unwrap();
        assert_eq!(a.pointer("/value/line"), Some(&json!(2)));
        assert_eq!(
            a.pointer("/value/value").and_then(Value::as_str),
            Some("é\n\"")
        );
    }

    #[test]
    fn documents_the_lone_surrogate_replacement() {
        // v0.1.9 JSON.parse preserves "\ud800" and "\udc00x"; Rust `String` cannot represent them.
        let node = read_json_lines("{\"a\":\"\\ud800\",\"b\":\"\\udc00x\"}", &comments(false))
            .unwrap()
            .unwrap();
        let a = member(Some(&node), "a").unwrap().unwrap();
        let b = member(Some(&node), "b").unwrap().unwrap();
        assert_eq!(
            a.pointer("/value/value").and_then(Value::as_str),
            Some("\u{FFFD}")
        );
        assert_eq!(
            b.pointer("/value/value").and_then(Value::as_str),
            Some("\u{FFFD}x")
        );
    }
}
