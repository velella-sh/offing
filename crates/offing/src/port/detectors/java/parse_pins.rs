//! Port of `src/detectors/java/parse-pins.ts`.

use super::jdk_version::jdk_declaration as shared_jdk_declaration;
use super::xml::{is_js_whitespace, js_trim};
use crate::port::required::CoreResult;
use crate::types::DetectorUnclassifiedReference;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 64 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 256;

static SDKKMANRC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^java[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*=[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*([^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+)$").expect("sdkmanrc")
});
static SKIP_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:path|ref):").expect("skip prefix"));

fn split_legacy_newlines(contents: &str) -> Vec<&str> {
    let bytes = contents.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\r' {
            lines.push(&contents[start..index]);
            if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
                index += 2;
            } else {
                index += 1;
            }
            start = index;
        } else if bytes[index] == b'\n' {
            lines.push(&contents[start..index]);
            index += 1;
            start = index;
        } else {
            index += 1;
        }
    }
    lines.push(&contents[start..]);
    lines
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

fn logical_lines(contents: &str) -> Vec<(String, usize)> {
    if contents.len() > MAXIMUM_INPUT_BYTES || contents.contains('\0') {
        return Vec::new();
    }
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    split_legacy_newlines(text)
        .into_iter()
        .enumerate()
        .filter_map(|(index, value)| {
            let trimmed = js_trim(value);
            if trimmed.is_empty()
                || trimmed.starts_with('#')
                || trimmed.encode_utf16().count() > MAXIMUM_LINE_LENGTH
            {
                None
            } else {
                Some((trimmed.to_owned(), index + 1))
            }
        })
        .collect()
}

fn restore_nel(value: &mut Value, sentinel: char) {
    match value {
        Value::String(text) => *text = text.replace(sentinel, "\u{0085}"),
        Value::Array(items) => {
            for item in items {
                restore_nel(item, sentinel);
            }
        }
        Value::Object(map) => {
            for item in map.values_mut() {
                restore_nel(item, sentinel);
            }
        }
        _ => {}
    }
}

// Core's shared js_trim trims U+0085, which JavaScript does not treat as whitespace.
fn protect_nel(text: &str) -> Option<(String, char)> {
    const NEL: char = '\u{0085}';
    if !text.contains(NEL) {
        return None;
    }
    let used: HashSet<char> = text.chars().collect();
    // Stay outside ASCII so the placeholder cannot complete a keyword or version.
    let sentinel = (0x80..=0x10FFFF)
        .filter_map(char::from_u32)
        .find(|character| !is_js_whitespace(*character) && !used.contains(character))?;
    Some((text.replace(NEL, &sentinel.to_string()), sentinel))
}

pub(super) fn jdk_declaration(role: &Value, text: &str, line: f64) -> CoreResult<Option<Value>> {
    let Some((protected, sentinel)) = protect_nel(text) else {
        return shared_jdk_declaration(role, text, line);
    };
    let mut result = shared_jdk_declaration(role, &protected, line)?;
    if let Some(value) = result.as_mut() {
        restore_nel(value, sentinel);
    }
    Ok(result)
}

fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn first_comment_hash(text: &str, spaced: bool) -> Option<usize> {
    let last_terminator = text
        .char_indices()
        .rev()
        .find(|(_, character)| is_line_terminator(*character))
        .map(|(index, _)| index);
    text.char_indices()
        .find(|(index, character)| {
            *character == '#'
                && (!spaced
                    || text[..*index]
                        .chars()
                        .next_back()
                        .is_some_and(is_js_whitespace))
                && last_terminator.is_none_or(|position| position < *index)
        })
        .map(|(index, _)| index)
}

fn split_js_whitespace(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    if line.is_empty() {
        parts.push("");
        return parts;
    }
    let mut start = 0usize;
    let mut chars = line.char_indices().peekable();
    while let Some((index, character)) = chars.next() {
        if is_js_whitespace(character) {
            parts.push(&line[start..index]);
            while let Some(&(_, next)) = chars.peek() {
                if is_js_whitespace(next) {
                    chars.next();
                } else {
                    break;
                }
            }
            start = match chars.peek() {
                Some(&(next_index, _)) => next_index,
                None => line.len(),
            };
        }
    }
    if start == line.len() {
        parts.push("");
    } else {
        parts.push(&line[start..]);
    }
    parts
}

pub(crate) fn parse_tool_version_entries(
    contents: &str,
    options: Option<&Value>,
) -> CoreResult<Vec<Value>> {
    let max_bytes = options
        .and_then(|options| options.get("maxBytes"))
        .and_then(Value::as_f64);
    let max_line = options
        .and_then(|options| options.get("maxLine"))
        .and_then(Value::as_f64);
    let legacy_newlines = options
        .and_then(|options| options.get("legacyNewlines"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let trim_before_limit = options
        .and_then(|options| options.get("trimBeforeLimit"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let spaced_comments = options
        .and_then(|options| options.get("spacedComments"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if let Some(max_bytes) = max_bytes
        && contents.len() as f64 > max_bytes
    {
        return Ok(Vec::new());
    }
    let lines = if legacy_newlines {
        split_legacy_newlines(contents)
    } else {
        split_crlf_lf(contents)
    };
    let mut entries = Vec::new();
    for (index, raw) in lines.into_iter().enumerate() {
        let text = js_trim(raw);
        let limited = if trim_before_limit { text } else { raw };
        if let Some(max_line) = max_line
            && limited.encode_utf16().count() as f64 > max_line
        {
            continue;
        }
        if text.starts_with('#') {
            continue;
        }
        let uncommented = match first_comment_hash(text, spaced_comments) {
            Some(position) => &text[..position],
            None => text,
        };
        let cleaned = js_trim(uncommented);
        let parts = split_js_whitespace(cleaned);
        let tool = parts.first().copied().unwrap_or("");
        if tool.is_empty() {
            continue;
        }
        let versions: Vec<Value> = parts
            .iter()
            .skip(1)
            .map(|version| Value::String((*version).to_owned()))
            .collect();
        entries.push(json!({
            "tool": tool,
            "versions": versions,
            "line": (index + 1) as u64,
        }));
    }
    Ok(entries)
}

fn strip_toml_comment(text: &str) -> &str {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut quote: Option<char> = None;
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index].1;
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
            return &text[..chars[index].0];
        }
        index += 1;
    }
    text
}

fn open_toml_brackets(text: &str) -> i64 {
    let mut depth = 0i64;
    let mut quote: Option<char> = None;
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if let Some(active) = quote {
            if character == '\\' && active == '"' {
                chars.next();
            } else if character == active {
                quote = None;
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        } else if character == '[' || character == '{' {
            depth += 1;
        } else if character == ']' || character == '}' {
            depth -= 1;
        }
    }
    depth
}

fn complete_triple_string(value: &str, delimiter: &str) -> bool {
    value.starts_with(delimiter)
        && value.ends_with(delimiter)
        && value.len() >= 6
        && !is_line_terminator_str(&value[3..value.len() - 3])
}

fn is_line_terminator_str(text: &str) -> bool {
    text.chars().any(is_line_terminator)
}

fn update_open_multiline(value: &str, multiline: &mut Option<&'static str>) {
    if value.starts_with("\"\"\"") && !complete_triple_string(value, "\"\"\"") {
        *multiline = Some("\"\"\"");
    } else if value.starts_with("'''") && !complete_triple_string(value, "'''") {
        *multiline = Some("'''");
    }
}

struct MiseKeyLine {
    key: String,
    line: u64,
}

struct MiseLineState {
    table: String,
    multiline: Option<&'static str>,
    open: i64,
    lines: Vec<MiseKeyLine>,
}

fn read_mise_header(state: &mut MiseLineState, text: &str) -> bool {
    let (prefix, suffix) = if text.starts_with("[[") {
        ("[[", "]]")
    } else {
        ("[", "]")
    };
    let Some(inner) = text
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
    else {
        return false;
    };
    if inner.is_empty() || is_line_terminator_str(inner) {
        return false;
    }
    state.table = js_trim(inner).to_owned();
    true
}

fn read_mise_key_value(state: &mut MiseLineState, text: &str, line_number: u64) -> bool {
    let Some(equals) = text.find('=') else {
        return false;
    };
    let key = js_trim(&text[..equals]);
    let value = js_trim(&text[equals + 1..]);
    let chars: Vec<char> = value.chars().collect();
    let quotes = chars
        .iter()
        .enumerate()
        .filter(|(index, character)| {
            **character == '"' && (*index == 0 || chars[index - 1] != '\\')
        })
        .count();
    let unbalanced = quotes % 2 == 1 && !(value.starts_with("\"\"\"") || value.starts_with("'''"));
    if key.is_empty() || unbalanced {
        return false;
    }
    update_open_multiline(value, &mut state.multiline);
    let depth = open_toml_brackets(value);
    if depth < 0 {
        return false;
    }
    if depth > 0 {
        state.open = depth;
    }
    if matches!(state.table.as_str(), "tools" | "\"tools\"" | "'tools'") {
        state.lines.push(MiseKeyLine {
            key: key.to_owned(),
            line: line_number,
        });
    }
    true
}

fn read_mise_line(state: &mut MiseLineState, raw: &str, line_number: u64) -> bool {
    if raw.encode_utf16().count() > 4096 {
        return false;
    }
    if let Some(delimiter) = state.multiline {
        if raw.contains(delimiter) {
            state.multiline = None;
        }
        return true;
    }
    let text = js_trim(strip_toml_comment(raw));
    if text.is_empty() {
        return true;
    }
    if state.open > 0 {
        state.open += open_toml_brackets(text);
        return state.open >= 0;
    }
    if text.starts_with('[') {
        read_mise_header(state, text)
    } else {
        read_mise_key_value(state, text, line_number)
    }
}

fn read_mise_key_lines(contents: &str) -> Option<Vec<MiseKeyLine>> {
    if contents.len() > 1024 * 1024 {
        return None;
    }
    let mut state = MiseLineState {
        table: String::new(),
        multiline: None,
        open: 0,
        lines: Vec::new(),
    };
    for (index, raw) in split_crlf_lf(contents).into_iter().enumerate() {
        if !read_mise_line(&mut state, raw, (index + 1) as u64) {
            return None;
        }
    }
    Some(state.lines)
}

fn parse_quoted_tool_key(key: &str) -> Result<Option<String>, ()> {
    let document = crate::port::detectors::python::toml_parser::parse_toml_with_options(
        &format!("{key} = 0"),
        32,
        true,
    )
    .ok_or(())?;
    let Value::Object(map) = document else {
        return Ok(None);
    };
    Ok(map.into_iter().next().map(|(key, _)| key))
}

pub(crate) fn parse_mise_pins_js(contents: &str) -> CoreResult<Vec<Value>> {
    let Some(lines) = read_mise_key_lines(contents) else {
        return Ok(Vec::new());
    };
    let Some(Value::Object(root)) =
        crate::port::detectors::python::toml_parser::parse_toml_with_options(contents, 32, true)
    else {
        return Ok(Vec::new());
    };
    let Some(Value::Object(tools)) = root.get("tools") else {
        return Ok(Vec::new());
    };
    let mut pins = Vec::new();
    for line in lines {
        let key = if line.key.starts_with('"') || line.key.starts_with('\'') {
            let Ok(parsed) = parse_quoted_tool_key(&line.key) else {
                return Ok(Vec::new());
            };
            let Some(key) = parsed else {
                continue;
            };
            key
        } else {
            line.key
        };
        let Some(raw) = tools.get(&key) else {
            continue;
        };
        pins.extend(crate::port::version_files::mise::pins_for_tool(
            raw,
            &key,
            line.line as f64,
        )?);
    }
    Ok(pins)
}

pub(crate) fn mise_declarations_with_js<F>(
    path: &str,
    contents: &str,
    parse: F,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Value>>
where
    F: Fn(&str, &str, f64) -> Option<Vec<Value>>,
{
    let mut declarations = Vec::new();
    for pin in parse_mise_pins_js(contents)? {
        let purl = pin.get("purl").and_then(Value::as_str).unwrap_or("");
        let value = pin.get("value").and_then(Value::as_str).unwrap_or("");
        let line = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let Some(parsed) = parse(purl, value, line) else {
            continue;
        };
        if parsed.is_empty() {
            unclassified.push(crate::port::version_files::mise::no_version_data(
                path, line, purl, value,
            )?);
        }
        declarations.extend(parsed);
    }
    Ok(declarations)
}

pub fn parse_java_version(contents: &str) -> CoreResult<Vec<Value>> {
    let lines = logical_lines(contents);
    let Some((text, line)) = lines.first() else {
        return Ok(Vec::new());
    };
    let declaration = jdk_declaration(&json!("pin"), text, *line as f64)?;
    Ok(declaration.into_iter().collect())
}

pub fn parse_sdkmanrc(contents: &str) -> CoreResult<Vec<Value>> {
    for (text, line) in logical_lines(contents) {
        let Some(captures) = SDKKMANRC.captures(&text) else {
            continue;
        };
        let value = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let declaration = jdk_declaration(&json!("pin"), value, line as f64)?;
        return Ok(declaration.into_iter().collect());
    }
    Ok(Vec::new())
}

pub fn parse_tool_versions(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.contains('\0') {
        return Ok(Vec::new());
    }
    let options = json!({
        "maxBytes": MAXIMUM_INPUT_BYTES,
        "maxLine": MAXIMUM_LINE_LENGTH,
        "legacyNewlines": true,
        "trimBeforeLimit": true,
        "spacedComments": true,
    });
    for entry in parse_tool_version_entries(contents, Some(&options))? {
        let tool = entry.get("tool").and_then(Value::as_str).unwrap_or("");
        let version = entry
            .get("versions")
            .and_then(Value::as_array)
            .and_then(|versions| versions.first())
            .and_then(Value::as_str)
            .unwrap_or("");
        if tool != "java" || version.is_empty() || SKIP_PREFIX.is_match(version) {
            continue;
        }
        let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let declaration = jdk_declaration(&json!("pin"), version, line)?;
        return Ok(declaration.into_iter().collect());
    }
    Ok(Vec::new())
}
