//! Port of `src/detectors/python/classifiers.ts`.

use crate::port::detectors::python::toml_parser::parse_toml_with_options;
use crate::port::detectors::python::types::Declaration;
use crate::port::detectors::rust::toml_lines::{read_toml_lines, string_value};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static CLASSIFIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Programming Language :: Python :: ([0-9]+\.[0-9]+)$").expect("classifier")
});
static OPENING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[ \t]*classifiers[ \t]*=[ \t]*\[").expect("opening"));

struct Entry {
    text: String,
    start: usize,
    end: usize,
    comma: Option<usize>,
    line: f64,
}

struct ClassifierList {
    entries: Vec<Entry>,
}

fn is_space(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

fn skip_trivia(chars: &[char], start: usize) -> usize {
    let mut cursor = start;
    while cursor < chars.len() {
        let next = chars[cursor];
        if next == '#' {
            cursor = match chars[cursor..]
                .iter()
                .position(|character| *character == '\n')
            {
                Some(offset) => cursor + offset + 1,
                None => chars.len(),
            };
        } else if is_space(next) {
            cursor += 1;
        } else {
            break;
        }
    }
    cursor
}

fn newlines(chars: &[char], start: usize, end: usize) -> usize {
    chars[start.min(chars.len())..end.min(chars.len())]
        .iter()
        .filter(|character| **character == '\n')
        .count()
}

fn item_end(chars: &[char], start: usize) -> Option<usize> {
    let quote = *chars.get(start)?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let mut index = start + 1;
    while index < chars.len() {
        let character = chars[index];
        if character == quote {
            return Some(index + 1);
        }
        if character == '\r' || character == '\n' {
            return None;
        }
        if quote == '"' && character == '\\' {
            index += 1;
            if matches!(
                chars.get(index),
                None | Some('\r' | '\n' | '\u{2028}' | '\u{2029}')
            ) {
                return None;
            }
        }
        index += 1;
    }
    None
}

fn list_at(contents: &[char], offset: usize, line: f64) -> Option<ClassifierList> {
    let utf16_offsets: Vec<usize> = std::iter::once(0)
        .chain(contents.iter().scan(0usize, |total, character| {
            *total += character.len_utf16();
            Some(*total)
        }))
        .collect();
    let tail: String = contents[offset.min(contents.len())..].iter().collect();
    let found = OPENING.find(&tail)?;
    let opening_len = found.as_str().chars().count();
    let mut cursor = offset + opening_len;
    let mut current_line = line;
    let mut entries = Vec::new();
    while cursor < contents.len() {
        let start = skip_trivia(contents, cursor);
        if contents.get(start) == Some(&']') {
            return Some(ClassifierList { entries });
        }
        let end = item_end(contents, start)?;
        let text: String = contents[start..end].iter().collect();
        let text = string_value(Some(&text)).ok().flatten()?;
        let separator = skip_trivia(contents, end);
        let marker = *contents.get(separator)?;
        if marker != ',' && marker != ']' {
            return None;
        }
        current_line += newlines(contents, cursor, start) as f64;
        entries.push(Entry {
            text,
            start: utf16_offsets[start],
            end: utf16_offsets[end],
            comma: if marker == ',' {
                Some(utf16_offsets[separator])
            } else {
                None
            },
            line: current_line,
        });
        if marker == ']' {
            return Some(ClassifierList { entries });
        }
        current_line += newlines(contents, end, separator) as f64;
        cursor = separator + 1;
    }
    None
}

fn entry_value(entry: &Entry) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("text".to_owned(), Value::String(entry.text.clone()));
    map.insert("start".to_owned(), json!(entry.start));
    map.insert("end".to_owned(), json!(entry.end));
    if let Some(comma) = entry.comma {
        map.insert("comma".to_owned(), json!(comma));
    }
    map.insert("line".to_owned(), json!(entry.line));
    Value::Object(map)
}

fn classifier_lists(contents: &str, document: &Value) -> CoreResult<Vec<ClassifierList>> {
    let allowed = |table: &str| -> Option<Value> {
        match table {
            "project" => document
                .get("project")
                .and_then(|project| project.get("classifiers"))
                .cloned(),
            "tool.poetry" => document
                .get("tool")
                .and_then(|tool| tool.get("poetry"))
                .and_then(|poetry| poetry.get("classifiers"))
                .cloned(),
            _ => None,
        }
    };
    let chars: Vec<char> = contents.chars().collect();
    let mut positions = vec![0usize];
    for (index, character) in chars.iter().enumerate() {
        if *character == '\n' {
            positions.push(index + 1);
        }
    }
    let mut lists = Vec::new();
    let Some(lines) = read_toml_lines(contents)? else {
        return Ok(lists);
    };
    for entry in lines {
        let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
        let array_table = entry
            .get("arrayTable")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if key != "classifiers" || array_table {
            continue;
        }
        let table = entry.get("table").and_then(Value::as_str).unwrap_or("");
        let Some(Value::Array(values)) = allowed(table) else {
            continue;
        };
        let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let offset = usize::try_from(line.max(0.0) as i64)
            .ok()
            .and_then(|line| line.checked_sub(1))
            .and_then(|index| positions.get(index).copied());
        let Some(offset) = offset else {
            continue;
        };
        let Some(source) = list_at(&chars, offset, line) else {
            continue;
        };
        if values.len() == source.entries.len()
            && values
                .iter()
                .enumerate()
                .all(|(index, value)| value.as_str() == Some(source.entries[index].text.as_str()))
        {
            lists.push(source);
        }
    }
    Ok(lists)
}

pub fn python_classifier_version(value: &str) -> Option<String> {
    CLASSIFIER
        .captures(value)
        .and_then(|found| found.get(1))
        .map(|value| value.as_str().to_owned())
}

pub fn classifier_declarations(
    path: &str,
    contents: &str,
    document: &Value,
) -> CoreResult<Vec<Declaration>> {
    let mut declarations = Vec::new();
    for list in classifier_lists(contents, document)? {
        for entry in list.entries {
            if let Some(value) = python_classifier_version(&entry.text) {
                declarations.push(Declaration {
                    path: path.to_owned(),
                    line: entry.line,
                    value: value.clone(),
                    kind: "Trove classifier".to_owned(),
                    identity: Some(value),
                    notebook: None,
                });
            }
        }
    }
    Ok(declarations)
}

pub fn classifier_lists_value(contents: &str, document: &Value) -> CoreResult<Vec<Value>> {
    Ok(classifier_lists(contents, document)?
        .into_iter()
        .map(|list| json!({"entries": list.entries.iter().map(entry_value).collect::<Vec<_>>()}))
        .collect())
}

pub fn parsed_classifier_lists(contents: &str) -> Vec<Value> {
    let Some(document @ Value::Object(_)) = parse_toml_with_options(contents, 32, true) else {
        return Vec::new();
    };
    classifier_lists(contents, &document)
        .map(|lists| {
            lists
                .into_iter()
                .map(|list| {
                    json!({"entries": list.entries.iter().map(entry_value).collect::<Vec<_>>()})
                })
                .collect()
        })
        .unwrap_or_default()
}
