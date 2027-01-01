//! Port of `src/detectors/rust/toml-lines.ts`.

use crate::port::required::{CoreResult, js_trim};
use serde_json::{Map, Value};

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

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

fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn strip_comment_internal(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut quote: Option<char> = None;
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        if let Some(active) = quote {
            if character == '\\' && active == '"' {
                index += 2;
                continue;
            }
            if character == active {
                quote = None;
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        } else if character == '#' {
            return chars[..index].iter().collect();
        }
        index += 1;
    }
    text.to_owned()
}

/// ```typescript
/// stripComment(text: string): string
/// ```
pub fn strip_comment(text: &str) -> CoreResult<String> {
    Ok(strip_comment_internal(text))
}

fn open_brackets_internal(text: &str) -> i64 {
    let chars: Vec<char> = text.chars().collect();
    let mut depth = 0i64;
    let mut quote: Option<char> = None;
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        if let Some(active) = quote {
            if character == '\\' && active == '"' {
                index += 2;
                continue;
            }
            if character == active {
                quote = None;
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        } else if character == '[' || character == '{' {
            depth += 1;
        } else if character == ']' || character == '}' {
            depth -= 1;
        }
        index += 1;
    }
    depth
}

/// ```typescript
/// openBrackets(text: string): number
/// ```
pub fn open_brackets(text: &str) -> CoreResult<f64> {
    Ok(open_brackets_internal(text) as f64)
}

/// ```typescript
/// stringValue(value: string | undefined): string | undefined
/// ```
pub fn string_value(value: Option<&str>) -> CoreResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let trimmed = js_trim(value);
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() < 2 {
        return Ok(None);
    }
    let first = chars[0];
    let last = chars[chars.len() - 1];
    if first == '"' && last == '"' {
        let inner = &chars[1..chars.len() - 1];
        let mut output = String::new();
        let mut index = 0usize;
        while index < inner.len() {
            let character = inner[index];
            if character == '"' {
                return Ok(None);
            }
            if character == '\\' {
                let Some(next) = inner.get(index + 1).copied() else {
                    return Ok(None);
                };
                if is_line_terminator(next) {
                    return Ok(None);
                }
                if next == '"' || next == '\\' {
                    output.push(next);
                } else {
                    output.push('\\');
                    output.push(next);
                }
                index += 2;
            } else {
                output.push(character);
                index += 1;
            }
        }
        return Ok(Some(output));
    }
    if first == '\'' && last == '\'' {
        let inner = &chars[1..chars.len() - 1];
        if inner.contains(&'\'') {
            return Ok(None);
        }
        return Ok(Some(inner.iter().collect()));
    }
    Ok(None)
}

struct TomlReader {
    lines: Vec<Value>,
    table: String,
    multiline: Option<String>,
    open: i64,
}

fn reader_from_value(value: &Value) -> TomlReader {
    TomlReader {
        lines: value
            .get("lines")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        table: value
            .get("table")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        multiline: value
            .get("multiline")
            .and_then(Value::as_str)
            .map(str::to_owned),
        open: value
            .get("open")
            .and_then(Value::as_f64)
            .map(|number| number as i64)
            .unwrap_or(0),
    }
}

fn open_multiline_internal(reader: &mut TomlReader, value: &str) {
    let count = value.chars().count();
    let complete_double = count >= 6 && value.starts_with("\"\"\"") && value.ends_with("\"\"\"");
    let complete_single = count >= 6 && value.starts_with("'''") && value.ends_with("'''");
    if value.starts_with("\"\"\"") && !complete_double {
        reader.multiline = Some("\"\"\"".to_owned());
    } else if value.starts_with("'''") && !complete_single {
        reader.multiline = Some("'''".to_owned());
    }
}

/// ```typescript
/// openMultiline(reader: Reader, value: string): void
/// ```
pub fn open_multiline(reader: &Value, value: &str) -> CoreResult<()> {
    let mut internal = reader_from_value(reader);
    open_multiline_internal(&mut internal, value);
    Ok(())
}

fn read_header_internal(reader: &mut TomlReader, text: &str, number: f64) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let array = text.starts_with("[[");
    let inner: Option<String> = if array {
        if chars.len() >= 5 && chars[chars.len() - 1] == ']' && chars[chars.len() - 2] == ']' {
            Some(chars[2..chars.len() - 2].iter().collect())
        } else {
            None
        }
    } else if chars.len() >= 3 && chars[0] == '[' && chars[chars.len() - 1] == ']' {
        Some(chars[1..chars.len() - 1].iter().collect())
    } else {
        None
    };
    let Some(inner) = inner else {
        return false;
    };
    let table = js_trim(&inner).to_owned();
    reader.table = table.clone();
    let mut map = Map::new();
    map.insert("line".to_owned(), number_value(number));
    map.insert("table".to_owned(), Value::String(table.clone()));
    map.insert("arrayTable".to_owned(), Value::Bool(array));
    map.insert("header".to_owned(), Value::String(table));
    reader.lines.push(Value::Object(map));
    true
}

/// ```typescript
/// readHeader(reader: Reader, text: string, number: number): boolean
/// ```
pub fn read_header(reader: &Value, text: &str, number: f64) -> CoreResult<bool> {
    let mut internal = reader_from_value(reader);
    Ok(read_header_internal(&mut internal, text, number))
}

fn count_unescaped_double_quotes(value: &str) -> usize {
    let chars: Vec<char> = value.chars().collect();
    let mut count = 0usize;
    for (index, character) in chars.iter().enumerate() {
        if *character == '"' && (index == 0 || chars[index - 1] != '\\') {
            count += 1;
        }
    }
    count
}

fn read_key_value_internal(reader: &mut TomlReader, text: &str, number: f64) -> bool {
    let Some(equals) = text.find('=') else {
        return false;
    };
    let key = js_trim(&text[..equals]).to_owned();
    let value = js_trim(&text[equals + 1..]).to_owned();
    let unbalanced_quote = count_unescaped_double_quotes(&value) % 2 == 1
        && !(value.starts_with("\"\"\"") || value.starts_with("'''"));
    if key.is_empty() || unbalanced_quote {
        return false;
    }
    open_multiline_internal(reader, &value);
    let depth = open_brackets_internal(&value);
    if depth < 0 {
        return false;
    }
    if depth > 0 {
        reader.open = depth;
    }
    let mut map = Map::new();
    map.insert("line".to_owned(), number_value(number));
    map.insert("table".to_owned(), Value::String(reader.table.clone()));
    map.insert("arrayTable".to_owned(), Value::Bool(false));
    map.insert("key".to_owned(), Value::String(key));
    if depth <= 0 {
        map.insert("value".to_owned(), Value::String(value));
    }
    reader.lines.push(Value::Object(map));
    true
}

/// ```typescript
/// readKeyValue(reader: Reader, text: string, number: number): boolean
/// ```
pub fn read_key_value(reader: &Value, text: &str, number: f64) -> CoreResult<bool> {
    let mut internal = reader_from_value(reader);
    Ok(read_key_value_internal(&mut internal, text, number))
}

fn read_line_internal(reader: &mut TomlReader, raw: &str, number: f64) -> bool {
    if raw.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
        return false;
    }
    if let Some(delimiter) = reader.multiline.clone() {
        if raw.contains(&delimiter) {
            reader.multiline = None;
        }
        return true;
    }
    let text = js_trim(&strip_comment_internal(raw)).to_owned();
    if text.is_empty() {
        return true;
    }
    if reader.open > 0 {
        reader.open += open_brackets_internal(&text);
        return reader.open >= 0;
    }
    if text.starts_with('[') {
        read_header_internal(reader, &text, number)
    } else {
        read_key_value_internal(reader, &text, number)
    }
}

/// ```typescript
/// readLine(reader: Reader, raw: string, number: number): boolean
/// ```
pub fn read_line(reader: &Value, raw: &str, number: f64) -> CoreResult<bool> {
    let mut internal = reader_from_value(reader);
    Ok(read_line_internal(&mut internal, raw, number))
}

fn split_crlf_lf(contents: &str) -> Vec<&str> {
    let bytes = contents.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(&contents[start..end]);
            start = index + 1;
        }
    }
    lines.push(&contents[start..]);
    lines
}

/// ```typescript
/// readTomlLines(contents: string): TomlLine[] | undefined
/// ```
pub fn read_toml_lines(contents: &str) -> CoreResult<Option<Vec<Value>>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(None);
    }
    let mut reader = TomlReader {
        lines: Vec::new(),
        table: String::new(),
        multiline: None,
        open: 0,
    };
    for (index, raw) in split_crlf_lf(contents).into_iter().enumerate() {
        if !read_line_internal(&mut reader, raw, (index + 1) as f64) {
            return Ok(None);
        }
    }
    Ok(Some(reader.lines))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_headers_and_key_values_with_lines() {
        assert_eq!(
            read_toml_lines("[package]\nname = \"x\" # comment\n[[bin]]\nname = \"y\"\n").unwrap(),
            Some(vec![
                json!({"line": 1, "table": "package", "arrayTable": false, "header": "package"}),
                json!({"line": 2, "table": "package", "arrayTable": false, "key": "name", "value": "\"x\""}),
                json!({"line": 3, "table": "bin", "arrayTable": true, "header": "bin"}),
                json!({"line": 4, "table": "bin", "arrayTable": false, "key": "name", "value": "\"y\""}),
            ])
        );
    }

    #[test]
    fn skips_multiline_strings_and_arrays() {
        let lines = read_toml_lines(
            "description = \"\"\"\nnot = \"a\"\n\"\"\"\nfeatures = [\n  \"a\",\n  \"b\",\n]\nafter = 1\n",
        )
        .unwrap()
        .unwrap();
        let pairs: Vec<(u64, Option<&str>)> = lines
            .iter()
            .map(|line| {
                (
                    line["line"].as_u64().unwrap(),
                    line.get("key").and_then(Value::as_str),
                )
            })
            .collect();
        assert_eq!(
            pairs,
            vec![
                (1, Some("description")),
                (4, Some("features")),
                (8, Some("after")),
            ]
        );
        assert!(lines[1].get("value").is_none());
    }

    #[test]
    fn reads_crlf_and_rejects_malformed_lines() {
        assert_eq!(
            read_toml_lines("[a]\r\nb = 1\r\n").unwrap(),
            Some(vec![
                json!({"line": 1, "table": "a", "arrayTable": false, "header": "a"}),
                json!({"line": 2, "table": "a", "arrayTable": false, "key": "b", "value": "1"}),
            ])
        );
        assert_eq!(read_toml_lines("[package\nname = \"x\"\n").unwrap(), None);
        assert_eq!(read_toml_lines("= \"x\"\n").unwrap(), None);
        assert_eq!(read_toml_lines("loose words\n").unwrap(), None);
        assert_eq!(read_toml_lines("name = \"x\n").unwrap(), None);
        assert_eq!(read_toml_lines("a = ]\n").unwrap(), None);
    }

    #[test]
    fn strips_comments_ignoring_strings_and_extracts_string_values() {
        assert_eq!(strip_comment("a = \"#\" # c").unwrap(), "a = \"#\" ");
        assert_eq!(strip_comment("a = '# x'").unwrap(), "a = '# x'");
        assert_eq!(open_brackets("[a, {b}]").unwrap(), 0.0);
        assert_eq!(open_brackets("\"[\"").unwrap(), 0.0);
        assert_eq!(
            string_value(Some(" \"a\\\"b\\\\c\" ")).unwrap(),
            Some("a\"b\\c".to_owned())
        );
        assert_eq!(
            string_value(Some("'a\\n'")).unwrap(),
            Some("a\\n".to_owned())
        );
        assert_eq!(string_value(Some("123")).unwrap(), None);
        assert_eq!(string_value(None).unwrap(), None);
    }

    #[test]
    fn bounds_lines_and_input() {
        let long = format!("name = \"{}\"\n", "x".repeat(MAXIMUM_LINE_LENGTH));
        assert_eq!(read_toml_lines(&long).unwrap(), None);
        let huge = "#".repeat(MAXIMUM_INPUT_BYTES + 1);
        assert_eq!(read_toml_lines(&huge).unwrap(), None);
    }
}
