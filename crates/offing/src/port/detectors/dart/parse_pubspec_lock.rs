//! Port of `src/detectors/dart/parse-pubspec-lock.ts`.

use super::parse_pubspec::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};
use crate::port::required::{CoreResult, js_trim};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

static PACKAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9_]*$").expect("package"));
static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
        .expect("version")
});
static TERM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:\^|>=|<=|>|<)?[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$",
    )
    .expect("term")
});
static TRAILER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:#.*)?$").expect("trailer"));
static COMMENT_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s#").expect("comment"));

fn is_js_space(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

fn trim_start_js(text: &str) -> &str {
    text.trim_start_matches(is_js_space)
}

fn trim_end_js(text: &str) -> &str {
    text.trim_end_matches(is_js_space)
}

fn constraint(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    if text.split_whitespace().all(|term| TERM.is_match(term)) {
        Some(text.to_owned())
    } else {
        None
    }
}

fn next_content_indent(lines: &[String], index: usize) -> Option<usize> {
    for (next, raw) in lines.iter().enumerate() {
        if next <= index {
            continue;
        }
        let body = trim_start_js(raw);
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        return Some(raw.encode_utf16().count() - body.encode_utf16().count());
    }
    None
}

struct Scalar {
    text: Option<String>,
    last: usize,
}

fn read_quoted(lines: &[String], first: &str, index: usize, column: usize) -> Option<Scalar> {
    let first_chars: Vec<char> = first.chars().collect();
    let quote = *first_chars.get(column)?;
    let mut text = String::new();
    let mut supported = true;
    let mut last = index;
    let mut position = column + 1;
    let mut current = first_chars;
    loop {
        let mut closed = false;
        while position < current.len() {
            let character = current[position];
            if quote == '"' && character == '\\' {
                supported = false;
                position += 2;
                continue;
            }
            if character == quote {
                if quote == '\'' && current.get(position + 1) == Some(&'\'') {
                    text.push('\'');
                    position += 2;
                    continue;
                }
                closed = true;
                break;
            }
            text.push(character);
            position += 1;
        }
        if closed {
            break;
        }
        last += 1;
        let following = lines.get(last)?;
        current = following.chars().collect();
        position = 0;
        supported = false;
    }
    let trailing: String = current.iter().skip(position + 1).collect();
    if !TRAILER.is_match(&trailing) {
        return None;
    }
    Some(Scalar {
        text: if supported { Some(text) } else { None },
        last,
    })
}

fn read_scalar(
    lines: &[String],
    line: &str,
    index: usize,
    start: usize,
    key_indent: usize,
) -> Option<Scalar> {
    let chars: Vec<char> = line.chars().collect();
    let mut column = start;
    while chars.get(column) == Some(&' ') {
        column += 1;
    }
    if column >= chars.len() || chars[column] == '#' {
        return Some(Scalar {
            text: None,
            last: index,
        });
    }
    let first = chars[column];
    if first == '"' || first == '\'' {
        return read_quoted(lines, line, index, column);
    }
    let rest: String = chars[column..].iter().collect();
    let text = match COMMENT_START.find(&rest) {
        Some(found) => trim_end_js(&rest[..found.start()]),
        None => trim_end_js(&rest),
    };
    if first == '[' || first == '{' {
        let close = if first == '[' { ']' } else { '}' };
        if !text.ends_with(close) {
            return None;
        }
        return Some(Scalar {
            text: None,
            last: index,
        });
    }
    let continued = next_content_indent(lines, index).unwrap_or(0) > key_indent;
    if continued || text.starts_with('>') || text.starts_with('|') {
        return Some(Scalar {
            text: None,
            last: index,
        });
    }
    Some(Scalar {
        text: Some(text.to_owned()),
        last: index,
    })
}

fn declared_key(body: &str) -> Option<(String, usize)> {
    let chars: Vec<char> = body.chars().collect();
    let first = *chars.first()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    let mut index = 1;
    while index < chars.len()
        && (chars[index].is_ascii_alphanumeric() || chars[index] == '_' || chars[index] == '-')
    {
        index += 1;
    }
    if chars.get(index) != Some(&':') {
        return None;
    }
    if let Some(next) = chars.get(index + 1)
        && !is_js_space(*next)
    {
        return None;
    }
    Some((chars[..index].iter().collect(), index + 1))
}

struct Field {
    text: Option<String>,
    line: usize,
}

struct PackageEntry {
    name: String,
    field_indent: Option<usize>,
    fields: IndexMap<String, Field>,
}

fn package_declaration(entry: Option<&PackageEntry>) -> Option<Value> {
    let entry = entry?;
    if !PACKAGE.is_match(&entry.name) {
        return None;
    }
    let source = entry
        .fields
        .get("source")
        .and_then(|field| field.text.as_deref());
    let version = entry.fields.get("version")?;
    let text = version.text.as_deref()?;
    if source != Some("hosted") || !VERSION.is_match(text) {
        return None;
    }
    Some(json!({
        "kind": "pub-package",
        "name": entry.name,
        "value": text,
        "line": version.line as f64,
    }))
}

enum Section {
    Packages,
    Sdks,
}

struct LockState {
    declarations: Vec<Value>,
    top_level: HashSet<String>,
    section: Option<Section>,
    child_indent: Option<usize>,
    child_keys: HashSet<String>,
    entry: Option<PackageEntry>,
}

fn close_entry(state: &mut LockState) {
    if let Some(declaration) = package_declaration(state.entry.as_ref()) {
        state.declarations.push(declaration);
    }
    state.entry = None;
}

fn scan_top_level(
    state: &mut LockState,
    lines: &[String],
    raw: &str,
    index: usize,
    body: &str,
) -> Option<usize> {
    close_entry(state);
    state.section = None;
    state.child_indent = None;
    state.child_keys = HashSet::new();
    let Some((name, width)) = declared_key(body) else {
        return Some(index);
    };
    if state.top_level.contains(&name) {
        return None;
    }
    state.top_level.insert(name.clone());
    let scalar = read_scalar(lines, raw, index, width, 0)?;
    let inline = js_trim(body.get(width..).unwrap_or(""));
    if (inline.is_empty() || inline.starts_with('#')) && name == "packages" {
        state.section = Some(Section::Packages);
    } else if (inline.is_empty() || inline.starts_with('#')) && name == "sdks" {
        state.section = Some(Section::Sdks);
    }
    Some(scalar.last)
}

fn scan_entry_field(
    state: &mut LockState,
    lines: &[String],
    raw: &str,
    index: usize,
    body: &str,
    indent: usize,
) -> Option<usize> {
    let entry = state.entry.as_mut()?;
    let field_indent = *entry.field_indent.get_or_insert(indent);
    if indent < field_indent {
        return None;
    }
    let Some((name, width)) = declared_key(body) else {
        return Some(index);
    };
    if indent != field_indent {
        return Some(index);
    }
    if entry.fields.contains_key(&name) {
        return None;
    }
    let key_line = index + 1;
    let scalar = read_scalar(lines, raw, index, indent + width, indent)?;
    entry.fields.insert(
        name,
        Field {
            text: scalar.text,
            line: key_line,
        },
    );
    Some(scalar.last)
}

fn scan_section_child(
    state: &mut LockState,
    lines: &[String],
    raw: &str,
    index: usize,
    body: &str,
    indent: usize,
) -> Option<usize> {
    close_entry(state);
    let Some((name, width)) = declared_key(body) else {
        return Some(index);
    };
    if !state.child_keys.insert(name.clone()) {
        return None;
    }
    let key_line = index + 1;
    let scalar = read_scalar(lines, raw, index, indent + width, indent)?;
    if matches!(state.section, Some(Section::Packages)) {
        let inline = js_trim(body.get(width..).unwrap_or(""));
        if inline.is_empty() || inline.starts_with('#') {
            state.entry = Some(PackageEntry {
                name,
                field_indent: None,
                fields: IndexMap::new(),
            });
        }
        return Some(scalar.last);
    }
    let Some(text) = scalar.text else {
        return Some(scalar.last);
    };
    let Some(value) = constraint(&text) else {
        return Some(scalar.last);
    };
    if name == "dart" {
        state
            .declarations
            .push(json!({"kind": "dart-sdk", "value": value, "line": key_line as f64}));
    } else if name == "flutter" {
        state
            .declarations
            .push(json!({"kind": "flutter-sdk", "value": value, "line": key_line as f64}));
    }
    Some(scalar.last)
}

fn scan_line(state: &mut LockState, lines: &[String], raw: &str, index: usize) -> Option<usize> {
    if raw.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
        return None;
    }
    let body = raw.trim_start_matches(' ');
    let indent = raw.encode_utf16().count() - body.encode_utf16().count();
    if js_trim(body).is_empty() || body.starts_with('#') {
        return Some(index);
    }
    if body.starts_with('\t') {
        return None;
    }
    if indent == 0 {
        return scan_top_level(state, lines, raw, index, body);
    }
    if state.section.is_none() {
        return Some(index);
    }
    let child_indent = *state.child_indent.get_or_insert(indent);
    if indent < child_indent {
        return None;
    }
    if indent > child_indent {
        return scan_entry_field(state, lines, raw, index, body, indent);
    }
    scan_section_child(state, lines, raw, index, body, indent)
}

pub fn parse_pubspec_lock(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let without_bom = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let lines: Vec<String> = without_bom
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect();
    let mut state = LockState {
        declarations: Vec::new(),
        top_level: HashSet::new(),
        section: None,
        child_indent: None,
        child_keys: HashSet::new(),
        entry: None,
    };
    let mut index = 0usize;
    while let Some(raw) = lines.get(index) {
        let Some(last) = scan_line(&mut state, &lines, raw, index) else {
            return Ok(Vec::new());
        };
        index = last + 1;
    }
    close_entry(&mut state);
    Ok(state.declarations)
}
