//! Port of `src/detectors/go/parse-go-work.ts`.

pub use crate::port::detectors::go::parse_go_mod::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};
use crate::port::detectors::go::parse_go_mod::{is_js_whitespace, version_declaration};
use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static DIRECTIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(go|toolchain)\s+(\S+)$").expect("regex"));
static USE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]*use[ \t]*\(([^)]*)\)").expect("regex"));
static USE_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]*use[ \t]+([^\s(].*)$").expect("regex"));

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

fn block_name_value(code: &str) -> Option<String> {
    let rest = code.strip_suffix('(')?;
    let rest = rest.trim_end_matches(is_js_whitespace);
    match rest {
        "use" => Some("use".to_owned()),
        "replace" => Some("replace".to_owned()),
        _ => None,
    }
}

/// ```typescript
/// blockName(code: string): "use" | "replace" | undefined
/// ```
pub fn block_name(code: &str) -> CoreResult<Option<String>> {
    Ok(block_name_value(code))
}

struct WorkState {
    block: Option<String>,
    malformed: bool,
}

fn work_line_value(code: &str, line: f64, state: &mut WorkState) -> Option<Value> {
    if state.block.is_some() {
        if code == ")" {
            state.block = None;
        } else if block_name_value(code).is_some() {
            state.malformed = true;
        }
        return None;
    }

    if let Some(start) = block_name_value(code) {
        state.block = Some(start);
        return None;
    }
    if code == ")" {
        state.malformed = true;
        return None;
    }

    if let Some(captures) = DIRECTIVE.captures(code) {
        let kind = captures.get(1).map(|capture| capture.as_str())?;
        let value = captures.get(2).map(|capture| capture.as_str())?;
        return version_declaration(kind, value, line);
    }
    None
}

/// ```typescript
/// workLine(code: string, line: number, state: WorkState): GoWorkDeclaration | undefined
/// ```
pub fn work_line(code: &str, line: f64, state: &Value) -> CoreResult<Option<Value>> {
    let mut internal = WorkState {
        block: state
            .get("block")
            .and_then(Value::as_str)
            .map(str::to_owned),
        malformed: state
            .get("malformed")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    };
    Ok(work_line_value(code, line, &mut internal))
}

fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn strip_line_comments(contents: &str) -> String {
    let chars: Vec<char> = contents.chars().collect();
    let mut result = String::with_capacity(contents.len());
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '/' && chars.get(index + 1) == Some(&'/') {
            index += 2;
            while index < chars.len() && !is_line_terminator(chars[index]) {
                index += 1;
            }
        } else {
            result.push(chars[index]);
            index += 1;
        }
    }
    result
}

/// ```typescript
/// goWorkUses(contents: string): string[]
/// ```
pub fn go_work_uses(contents: &str) -> CoreResult<Vec<String>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let code = strip_line_comments(contents);
    let mut candidates: Vec<String> = Vec::new();
    for captures in USE_BLOCK.captures_iter(&code) {
        let Some(inner) = captures.get(1) else {
            continue;
        };
        for line in inner.as_str().split('\n') {
            candidates.push(line.to_owned());
        }
    }
    for captures in USE_LINE.captures_iter(&code) {
        if let Some(inner) = captures.get(1) {
            candidates.push(inner.as_str().to_owned());
        }
    }
    let mut uses = Vec::new();
    for line in candidates {
        let trimmed = js_trim(&line);
        let stripped = if trimmed.len() >= 2
            && trimmed.starts_with('"')
            && trimmed.ends_with('"')
            && !trimmed[1..trimmed.len() - 1]
                .chars()
                .any(is_line_terminator)
        {
            &trimmed[1..trimmed.len() - 1]
        } else {
            trimmed
        };
        if !stripped.is_empty() {
            uses.push(stripped.to_owned());
        }
    }
    Ok(uses)
}

/// ```typescript
/// parseGoWork(contents: string): GoWorkDeclaration[]
/// ```
pub fn parse_go_work(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    let mut state = WorkState {
        block: None,
        malformed: false,
    };
    for (index, raw_line) in split_crlf_lf(contents).into_iter().enumerate() {
        if raw_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let without_comment = match raw_line.find("//") {
            Some(offset) => &raw_line[..offset],
            None => raw_line,
        };
        let code = js_trim(without_comment);
        if let Some(declaration) = work_line_value(code, (index + 1) as f64, &mut state) {
            declarations.push(declaration);
        }
    }
    if state.block.is_some() || state.malformed {
        return Ok(Vec::new());
    }
    Ok(declarations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_positive_work_fixture() {
        let contents = include_str!("../../../../../../tests/fixtures/go/positive/go.work.fixture");
        assert_eq!(
            parse_go_work(contents).unwrap(),
            vec![
                json!({"kind": "go", "value": "1.22.4", "line": 1}),
                json!({"kind": "toolchain", "value": "go1.23.1", "line": 3}),
            ]
        );
    }

    #[test]
    fn malformed_work_returns_nothing() {
        let contents = include_str!("../../../../../../tests/fixtures/go/positive/go.work.fixture");
        assert_eq!(parse_go_work(contents).unwrap().len(), 2);
        assert!(
            parse_go_work("go 1.22.4\nreplace (\nexample.com/old => ./new\n")
                .unwrap()
                .is_empty()
        );
        assert!(parse_go_work(")\ngo 1.22.4\n").unwrap().is_empty());
    }

    #[test]
    fn bounds_and_crlf_work() {
        let oversized = "x".repeat(MAXIMUM_INPUT_BYTES + 1);
        assert!(parse_go_work(&oversized).unwrap().is_empty());
        let long = "x".repeat(MAXIMUM_LINE_LENGTH + 1);
        let contents = format!("{long}\r\ngo 1.21.0\r\ntoolchain go1.22.2\r\n");
        assert_eq!(
            parse_go_work(&contents).unwrap(),
            vec![
                json!({"kind": "go", "value": "1.21.0", "line": 2}),
                json!({"kind": "toolchain", "value": "go1.22.2", "line": 3}),
            ]
        );
    }

    #[test]
    fn extracts_uses_from_blocks_and_lines() {
        assert_eq!(
            go_work_uses("go 1.22\nuse (\n  ./a // one\n  \"./b\"\n)\nuse .\n").unwrap(),
            vec!["./a", "./b", "."]
        );
    }

    #[test]
    fn block_name_matches_whitespace_variants() {
        assert_eq!(block_name("use (").unwrap(), Some("use".to_owned()));
        assert_eq!(
            block_name("replace\t(").unwrap(),
            Some("replace".to_owned())
        );
        assert_eq!(block_name("use").unwrap(), None);
    }
}
