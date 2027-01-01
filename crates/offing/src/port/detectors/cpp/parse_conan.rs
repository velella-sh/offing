//! Port of `src/detectors/cpp/parse-conan.ts`.

use crate::port::detectors::special_support::{
    is_js_space, js_space_pattern, js_trim, split_crlf_lines,
};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_][A-Za-z0-9_.+-]*$").expect("conan name"));
static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_.+-]*$").expect("conan version"));
static SECTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[([^\[\]]+)\]$").expect("section"));
static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r"^\s*requires\s*=\s*(.*)$")).expect("assignment")
});
static CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"self\.requires\s*\(")).expect("call"));
static MARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^\u{0000}([0-9]+)\u{0000}$").expect("marker"));
static PREFIXES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:r|u|b|f|rb|br|rf|fr)$").expect("prefix"));

fn split_lines(contents: &str) -> Vec<String> {
    split_crlf_lines(contents)
}

fn requirement(raw: &str) -> Option<(String, String)> {
    let reference = js_trim(raw);
    if reference.is_empty()
        || reference.chars().any(is_js_space)
        || reference.contains('$')
        || reference.contains('}')
        || reference.contains('{')
    {
        return None;
    }
    let slash = reference.find('/')?;
    if slash == 0 {
        return None;
    }
    let name = &reference[..slash];
    if !NAME.is_match(name) {
        return None;
    }
    let mut value = &reference[slash + 1..];
    if let Some(channel) = value.find('@') {
        value = &value[..channel];
    }
    if let Some(revision) = value.find('#') {
        value = &value[..revision];
    }
    if !VERSION.is_match(value) {
        return None;
    }
    Some((name.to_owned(), value.to_owned()))
}

fn declaration_at(reference: (String, String), line: f64) -> Value {
    json!({"kind": "conan-requirement", "name": reference.0, "value": reference.1, "line": line})
}

pub fn parse_conanfile_txt(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    let mut in_requires = false;
    for (index, raw_line) in split_lines(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let text = js_trim(&raw_line);
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if text.starts_with('[') {
            let header = SECTION
                .captures(text)
                .and_then(|found| found.get(1))
                .map(|found| js_trim(found.as_str()));
            in_requires = header == Some("requires");
            continue;
        }
        if !in_requires {
            continue;
        }
        if let Some(reference) = requirement(text) {
            declarations.push(declaration_at(reference, (index + 1) as f64));
        }
    }
    Ok(declarations)
}

#[derive(Default)]
struct PythonState {
    triple: Option<String>,
}

struct ScannedLine {
    code: String,
    literals: Vec<String>,
    dynamic: Vec<bool>,
}

fn resume_triple_string(chars: &[char], state: &mut PythonState, index: usize) -> Option<isize> {
    let triple: Vec<char> = state.triple.clone()?.chars().collect();
    let Some(found) = find_chars(chars.get(index..).unwrap_or(&[]), &triple) else {
        return Some(-1);
    };
    state.triple = None;
    Some((index + found + triple.len()) as isize)
}

fn strip_string_prefix(code: &str) -> (String, String) {
    let chars: Vec<char> = code.chars().collect();
    if chars.is_empty() {
        return (code.to_owned(), String::new());
    }
    let tail: String = if chars.len() >= 2
        && chars[chars.len() - 1].is_ascii_alphabetic()
        && chars[chars.len() - 2].is_ascii_alphabetic()
    {
        chars[chars.len() - 2..].iter().collect()
    } else if chars[chars.len() - 1].is_ascii_alphabetic() {
        chars[chars.len() - 1..].iter().collect()
    } else {
        return (code.to_owned(), String::new());
    };
    if !PREFIXES.is_match(&tail) {
        return (code.to_owned(), String::new());
    }
    let kept: String = chars[..chars.len() - tail.chars().count()].iter().collect();
    (kept, tail.to_lowercase())
}

fn read_quoted_literal(
    line: &[char],
    start: usize,
    quote: char,
    raw: bool,
) -> Option<(String, usize)> {
    let mut value = String::new();
    let mut index = start;
    while index < line.len() {
        let next = line[index];
        if next == '\\' && !raw {
            let escaped = *line.get(index + 1)?;
            value.push(escaped);
            index += 2;
            continue;
        }
        if next == quote {
            return Some((value, index + 1));
        }
        value.push(next);
        index += 1;
    }
    None
}

fn scan_python_line(line: &str, state: &mut PythonState) -> Option<ScannedLine> {
    let chars: Vec<char> = line.chars().collect();
    let mut code = String::new();
    let mut literals = Vec::new();
    let mut dynamic = Vec::new();
    let mut index = 0usize;

    while index < chars.len() {
        if let Some(resumed) = resume_triple_string(&chars, state, index) {
            if resumed == -1 {
                return Some(ScannedLine {
                    code,
                    literals,
                    dynamic,
                });
            }
            index = resumed as usize;
            continue;
        }
        let character = chars[index];
        if character == '#' {
            break;
        }
        if character != '"' && character != '\'' {
            code.push(character);
            index += 1;
            continue;
        }
        let triple = index + 2 < chars.len()
            && chars[index + 1] == character
            && chars[index + 2] == character;
        let quote = if triple {
            character.to_string().repeat(3)
        } else {
            character.to_string()
        };
        let (kept, prefix) = strip_string_prefix(&code);
        code = kept;
        if triple {
            let quote_chars: Vec<char> = quote.chars().collect();
            let tail: Vec<char> = chars[index + quote_chars.len()..].to_vec();
            if let Some(offset) = find_chars(&tail, &quote_chars) {
                index = index + quote_chars.len() + offset + quote_chars.len();
                continue;
            }
            state.triple = Some(quote);
            return Some(ScannedLine {
                code,
                literals,
                dynamic,
            });
        }
        let (literal, next) =
            read_quoted_literal(&chars, index + 1, character, prefix.contains('r'))?;
        index = next;
        dynamic.push(prefix.contains('f') || prefix.contains('b'));
        literals.push(literal);
        code.push_str(&format!("\u{0000}{}\u{0000}", literals.len() - 1));
    }
    Some(ScannedLine {
        code,
        literals,
        dynamic,
    })
}

fn find_chars(haystack: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .find(|&index| haystack[index..index + needle.len()] == *needle)
}

fn literals_in(expression: &str) -> Option<Vec<usize>> {
    let mut text = js_trim(expression);
    if text.is_empty() {
        return Some(Vec::new());
    }
    if (text.starts_with('(') && text.ends_with(')'))
        || (text.starts_with('[') && text.ends_with(']'))
    {
        text = js_trim(&text[1..text.len() - 1]);
    }
    if text.is_empty() {
        return Some(Vec::new());
    }
    let mut indices = Vec::new();
    for part in text.split(',') {
        let trimmed = js_trim(part);
        if trimmed.is_empty() {
            continue;
        }
        let marker = MARKER.captures(trimmed)?;
        indices.push(marker.get(1)?.as_str().parse().ok()?);
    }
    Some(indices)
}

fn first_argument(args: &str) -> Option<String> {
    let chars: Vec<char> = args.chars().collect();
    let mut depth = 0isize;
    for (index, character) in chars.iter().enumerate() {
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => return Some(chars[..index].iter().collect()),
            _ => {}
        }
    }
    let trimmed = js_trim(args);
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn closing_parenthesis(code: &str, open: usize) -> Option<usize> {
    let chars: Vec<char> = code.chars().collect();
    let mut depth = 0isize;
    for (index, character) in chars.iter().enumerate().skip(open) {
        if *character == '(' {
            depth += 1;
        } else if *character == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

fn push_requirements(
    declarations: &mut Vec<Value>,
    scanned: &ScannedLine,
    indices: &[usize],
    line: f64,
) {
    for &literal in indices {
        if scanned.dynamic.get(literal).copied().unwrap_or(false) {
            continue;
        }
        let raw = scanned
            .literals
            .get(literal)
            .map(String::as_str)
            .unwrap_or("");
        if let Some(reference) = requirement(raw) {
            declarations.push(declaration_at(reference, line));
        }
    }
}

fn read_assignment_requirements(declarations: &mut Vec<Value>, scanned: &ScannedLine, line: f64) {
    let Some(assignment) = ASSIGNMENT
        .captures(&scanned.code)
        .and_then(|found| found.get(1))
        .map(|found| found.as_str().to_owned())
    else {
        return;
    };
    if let Some(indices) = literals_in(&assignment) {
        push_requirements(declarations, scanned, &indices, line);
    }
}

fn read_call_requirements(declarations: &mut Vec<Value>, scanned: &ScannedLine, line: f64) {
    let chars: Vec<char> = scanned.code.chars().collect();
    let mut search = 0usize;
    while search <= chars.len() {
        let remaining: String = chars[search..].iter().collect();
        let Some(found) = CALL.find(&remaining) else {
            break;
        };
        let relative = remaining[..found.start()].chars().count();
        let start = search + relative;
        let matched: Vec<char> = found.as_str().chars().collect();
        let open = start + matched.len() - 1;
        let Some(close) = closing_parenthesis(&scanned.code, open) else {
            search = start + matched.len();
            continue;
        };
        let body: String = chars[open + 1..close].iter().collect();
        search = close + 1;
        let Some(argument) = first_argument(&body) else {
            continue;
        };
        let Some(marker) = MARKER.captures(js_trim(&argument)) else {
            continue;
        };
        let Some(index) = marker.get(1).and_then(|m| m.as_str().parse::<usize>().ok()) else {
            continue;
        };
        push_requirements(declarations, scanned, &[index], line);
    }
}

pub fn parse_conanfile_py(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    let mut state = PythonState::default();
    for (index, raw_line) in split_lines(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let line = (index + 1) as f64;
        let Some(scanned) = scan_python_line(&raw_line, &mut state) else {
            return Ok(Vec::new());
        };
        read_assignment_requirements(&mut declarations, &scanned, line);
        read_call_requirements(&mut declarations, &scanned, line);
    }
    if state.triple.is_some() {
        return Ok(Vec::new());
    }
    Ok(declarations)
}
