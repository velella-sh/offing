//! Port of `src/detectors/shell/parse-powershell.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PowerShellVersionDeclaration {
    pub kind: String,
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug)]
struct Token {
    text: String,
    line: usize,
    is_string: bool,
}

struct State {
    source: Vec<char>,
    lines: Vec<String>,
    tokens: Vec<Token>,
    directives: Vec<PowerShellVersionDeclaration>,
    stack: Vec<char>,
    index: usize,
    line: usize,
    continued_line: usize,
}

static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+\.\d+(?:\.\d+){0,2}$").expect("powershell version regex"));
static REQUIRES_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*#requires\s+-version\s+(\d+\.\d+(?:\.\d+){0,2})\s*$")
        .expect("requires version regex")
});

fn is_js_space(character: char) -> bool {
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

fn starts_with(state: &State, pattern: &str) -> bool {
    pattern
        .chars()
        .enumerate()
        .all(|(offset, expected)| state.source.get(state.index + offset) == Some(&expected))
}

fn char_at(state: &State, index: usize) -> Option<char> {
    state.source.get(index).copied()
}

fn skip_block_comment(state: &mut State) -> bool {
    let mut depth = 1i32;
    state.index += 2;
    while state.index < state.source.len() && depth > 0 {
        if starts_with(state, "<#") {
            depth += 1;
            state.index += 2;
        } else if starts_with(state, "#>") {
            depth -= 1;
            state.index += 2;
        } else {
            if char_at(state, state.index) == Some('\n') {
                state.line += 1;
            }
            state.index += 1;
        }
    }
    depth == 0
}

fn read_comment(state: &mut State) {
    let start = state.index;
    let stop = state.source[start..]
        .iter()
        .position(|character| *character == '\n')
        .map(|offset| start + offset)
        .unwrap_or(state.source.len());
    let text: String = state.source[start..stop].iter().collect();
    if let Some(whole) = state.lines.get(state.line - 1).cloned()
        && state.line != state.continued_line
        && whole.encode_utf16().count() <= MAXIMUM_LINE_LENGTH
        && let Some(captures) = REQUIRES_VERSION.captures(&whole)
        && whole.trim_start_matches(is_js_space) == text
        && let Some(value) = captures.get(1)
    {
        state.directives.push(PowerShellVersionDeclaration {
            kind: "powershell-version".to_owned(),
            value: value.as_str().to_owned(),
            line: state.line,
        });
    }
    state.index = stop;
}

fn read_here_string(state: &mut State) -> bool {
    let quote = char_at(state, state.index + 1).unwrap_or('\'');
    let close = [quote, '@'];
    let start_line = state.line;
    state.index += 3;
    state.line += 1;
    while state.index < state.source.len() {
        if state.source.get(state.index) == Some(&close[0])
            && state.source.get(state.index + 1) == Some(&close[1])
            && state.source.get(state.index - 1) == Some(&'\n')
        {
            state.index += 2;
            state.tokens.push(Token {
                text: "<here-string>".to_owned(),
                line: start_line,
                is_string: false,
            });
            return true;
        }
        if state.source.get(state.index) == Some(&'\n') {
            state.line += 1;
        }
        state.index += 1;
    }
    false
}

fn read_quoted(state: &mut State) -> bool {
    let quote = char_at(state, state.index).unwrap_or('\'');
    let start_line = state.line;
    let mut text = String::new();
    let mut literal = true;
    state.index += 1;
    while state.index < state.source.len() {
        let next = char_at(state, state.index).unwrap_or('\0');
        if next == quote {
            if char_at(state, state.index + 1) == Some(quote) {
                text.push(quote);
                state.index += 2;
                continue;
            }
            state.index += 1;
            state.tokens.push(Token {
                text: if literal {
                    text
                } else {
                    "<dynamic>".to_owned()
                },
                line: start_line,
                is_string: true,
            });
            return true;
        }
        if quote == '"' && next == '`' {
            literal = false;
            if char_at(state, state.index + 1) == Some('\n') {
                state.line += 1;
            }
            state.index += 2;
            continue;
        }
        if quote == '"' && next == '$' {
            literal = false;
        }
        if next == '\n' {
            state.line += 1;
        }
        text.push(next);
        state.index += 1;
    }
    false
}

fn read_backtick(state: &mut State) {
    if char_at(state, state.index + 1) == Some('\n') {
        state.line += 1;
        state.continued_line = state.line;
        state.index += 2;
        return;
    }
    state.tokens.push(Token {
        text: "<escaped>".to_owned(),
        line: state.line,
        is_string: false,
    });
    state.index += 2;
}

fn is_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric()
        || character == '_'
        || character == '.'
        || character == '$'
        || character == '-'
}

fn read_punctuation_or_word(state: &mut State) -> bool {
    let Some(character) = char_at(state, state.index) else {
        return true;
    };
    if "([{".contains(character) {
        state.stack.push(character);
    }
    if ")]}".contains(character) {
        let expected = match character {
            ')' => Some('('),
            ']' => Some('['),
            '}' => Some('{'),
            _ => None,
        };
        if state.stack.pop() != expected {
            return false;
        }
    }
    let start = state.index;
    let mut end = start;
    while let Some(character) = state.source.get(end).copied() {
        if !is_word_character(character) {
            break;
        }
        end += 1;
    }
    if end > start {
        let text: String = state.source[start..end].iter().collect();
        state.tokens.push(Token {
            text,
            line: state.line,
            is_string: false,
        });
        state.index = end;
    } else {
        state.tokens.push(Token {
            text: character.to_string(),
            line: state.line,
            is_string: false,
        });
        state.index += 1;
    }
    true
}

fn scan_token(state: &mut State) -> bool {
    let Some(character) = char_at(state, state.index) else {
        return true;
    };
    if character == '\n' {
        state.line += 1;
        state.index += 1;
        return true;
    }
    if is_js_space(character) {
        state.index += 1;
        return true;
    }
    if starts_with(state, "<#") {
        return skip_block_comment(state);
    }
    if character == '#' {
        read_comment(state);
        return true;
    }
    if character == '@'
        && matches!(char_at(state, state.index + 1), Some('\'') | Some('"'))
        && char_at(state, state.index + 2) == Some('\n')
    {
        return read_here_string(state);
    }
    if character == '\'' || character == '"' {
        return read_quoted(state);
    }
    if character == '`' {
        read_backtick(state);
        return true;
    }
    read_punctuation_or_word(state)
}

fn manifest_version_at(
    tokens: &[Token],
    lines: &[String],
    n: usize,
) -> Option<PowerShellVersionDeclaration> {
    let token = tokens.get(n)?;
    let previous = tokens.get(n - 1)?;
    if previous.line == token.line && previous.text != "{" && previous.text != ";" {
        return None;
    }
    let value = tokens.get(n + 2)?;
    let after = tokens.get(n + 3);
    if tokens.get(n + 1)?.text != "=" || !value.is_string || !VERSION.is_match(&value.text) {
        return None;
    }
    if let Some(after) = after
        && after.line == value.line
        && after.text != ";"
        && after.text != "}"
    {
        return None;
    }
    let line_text = lines.get(value.line - 1)?;
    if line_text.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
        return None;
    }
    Some(PowerShellVersionDeclaration {
        kind: "powershell-version".to_owned(),
        value: value.text.clone(),
        line: value.line,
    })
}

fn manifest_versions(
    tokens: &[Token],
    lines: &[String],
) -> Option<Vec<PowerShellVersionDeclaration>> {
    if tokens.first().map(|token| token.text.as_str()) != Some("@")
        || tokens.get(1).map(|token| token.text.as_str()) != Some("{")
        || tokens.last().map(|token| token.text.as_str()) != Some("}")
    {
        return None;
    }
    let mut results = Vec::new();
    let mut depth = 0i64;
    for n in 1..tokens.len() {
        let token = tokens.get(n)?;
        if !token.is_string
            && token
                .text
                .chars()
                .any(|character| "([{".contains(character))
        {
            depth += 1;
        }
        if !token.is_string
            && token
                .text
                .chars()
                .any(|character| ")]}".contains(character))
        {
            depth -= 1;
        }
        if depth == 0 && n != tokens.len() - 1 {
            return None;
        }
        if depth != 1 || token.text.to_lowercase() != "powershellversion" {
            continue;
        }
        if let Some(declaration) = manifest_version_at(tokens, lines, n) {
            results.push(declaration);
        }
    }
    Some(results)
}

/// Bounded, literal-only PowerShell declaration reader. Never evaluates scripts.
pub fn parse_power_shell(contents: &str) -> Vec<PowerShellVersionDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let without_bom = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let normalized = without_bom.replace("\r\n", "\n").replace('\r', "\n");
    let source: Vec<char> = normalized.chars().collect();
    let lines: Vec<String> = normalized.split('\n').map(str::to_owned).collect();
    let mut state = State {
        source,
        lines,
        tokens: Vec::new(),
        directives: Vec::new(),
        stack: Vec::new(),
        index: 0,
        line: 1,
        continued_line: 0,
    };
    while state.index < state.source.len() {
        if !scan_token(&mut state) {
            return Vec::new();
        }
    }
    if !state.stack.is_empty() {
        return Vec::new();
    }
    let manifest = manifest_versions(&state.tokens, &state.lines).unwrap_or_default();
    let mut declarations = state.directives;
    declarations.extend(manifest);
    declarations.sort_by_key(|declaration| declaration.line);
    declarations
}
