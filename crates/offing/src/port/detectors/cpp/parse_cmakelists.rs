//! Port of `src/detectors/cpp/parse-cmakelists.ts`.

use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+(?:\.[0-9]+)*$").expect("version"));
static LANGUAGE_STANDARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+$").expect("standard"));
static COMPILER_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9_.+-]*$").expect("compiler id"));

#[derive(Clone, Debug)]
struct Token {
    value: String,
    quoted: bool,
    line: f64,
}

impl Token {
    fn to_value(&self) -> Value {
        json!({"value": self.value, "quoted": self.quoted, "line": self.line})
    }
}

fn is_space(character: char) -> bool {
    character.is_whitespace()
}

struct CommandScanner {
    text: Vec<char>,
    commands: Vec<Vec<Token>>,
    tokens: Option<Vec<Token>>,
    pending: Option<Token>,
    depth: usize,
    line: usize,
    index: usize,
}

impl CommandScanner {
    fn new(text: &str) -> Self {
        Self {
            text: text.chars().collect(),
            commands: Vec::new(),
            tokens: None,
            pending: None,
            depth: 0,
            line: 1,
            index: 0,
        }
    }

    fn char_at(&self, index: usize) -> Option<char> {
        self.text.get(index).copied()
    }

    fn scan(mut self) -> Option<Vec<Vec<Token>>> {
        while self.index < self.text.len() {
            if !self.step() {
                return None;
            }
        }
        if self.tokens.is_none() {
            Some(self.commands)
        } else {
            None
        }
    }

    fn step(&mut self) -> bool {
        let character = self.char_at(self.index).unwrap_or('\0');
        if character == '\n' {
            self.line += 1;
            self.index += 1;
        } else if is_space(character) {
            self.index += 1;
        } else if character == '#' {
            return self.skip_comment();
        } else if character == '(' {
            self.open();
        } else if character == ')' {
            return self.close();
        } else if character == '"' {
            return self.read_quoted();
        } else {
            self.read_word();
        }
        true
    }

    fn emit(&mut self, token: Token) {
        if let Some(tokens) = &mut self.tokens {
            tokens.push(token);
        } else {
            self.pending = Some(token);
        }
    }

    fn bracket_comment(&self, start: usize) -> Option<(usize, usize)> {
        if self.char_at(start) != Some('[') {
            return None;
        }
        let mut index = start + 1;
        let mut equals = 0usize;
        while self.char_at(index) == Some('=') {
            equals += 1;
            index += 1;
        }
        (self.char_at(index) == Some('[')).then_some((equals, index + 1))
    }

    fn skip_comment(&mut self) -> bool {
        let Some((equals, body)) = self.bracket_comment(self.index + 1) else {
            while self.index < self.text.len() && self.text[self.index] != '\n' {
                self.index += 1;
            }
            return true;
        };
        let close: String = format!("]{}]", "=".repeat(equals));
        let close_chars: Vec<char> = close.chars().collect();
        let Some(end) = find_chars(&self.text, &close_chars, body) else {
            return false;
        };
        let mut cursor = self.index;
        while cursor < end + close_chars.len() {
            if self.text[cursor] == '\n' {
                self.line += 1;
            }
            cursor += 1;
        }
        self.index = end + close_chars.len();
        true
    }

    fn open(&mut self) {
        if self.tokens.is_none() {
            self.tokens = Some(match self.pending.take() {
                Some(token) => vec![token],
                None => Vec::new(),
            });
            self.depth = 0;
        } else {
            self.depth += 1;
        }
        self.index += 1;
    }

    fn close(&mut self) -> bool {
        if self.tokens.is_none() {
            return false;
        }
        if self.depth > 0 {
            self.depth -= 1;
        } else {
            if let Some(tokens) = self.tokens.take() {
                self.commands.push(tokens);
            }
        }
        self.index += 1;
        true
    }

    fn read_quoted(&mut self) -> bool {
        let token_line = self.line as f64;
        let mut value = String::new();
        let mut closed = false;
        self.index += 1;
        while self.index < self.text.len() {
            let next = self.text[self.index];
            if next == '\\' {
                let Some(escaped) = self.char_at(self.index + 1) else {
                    break;
                };
                if escaped == '\n' {
                    self.line += 1;
                } else {
                    value.push(escaped);
                }
                self.index += 2;
                continue;
            }
            if next == '"' {
                self.index += 1;
                closed = true;
                break;
            }
            if next == '\n' {
                self.line += 1;
            }
            value.push(next);
            self.index += 1;
        }
        if !closed {
            return false;
        }
        self.emit(Token {
            value,
            quoted: true,
            line: token_line,
        });
        true
    }

    fn read_word(&mut self) {
        let start = self.index;
        while self.index < self.text.len() {
            let character = self.text[self.index];
            if is_space(character) || matches!(character, '(' | ')' | '"' | '#') {
                break;
            }
            self.index += 1;
        }
        if self.index == start {
            self.index += 1;
            return;
        }
        let value: String = self.text[start..self.index].iter().collect();
        let line = self.line as f64;
        self.emit(Token {
            value,
            quoted: false,
            line,
        });
    }
}

fn find_chars(haystack: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (from..=haystack.len() - needle.len())
        .find(|&index| haystack[index..index + needle.len()] == *needle)
}

fn literal(token: Option<&Token>) -> bool {
    token.is_some_and(|token| !token.value.is_empty() && !token.value.contains('$'))
}

fn cmake_minimum_required(args: &[Token]) -> Option<Value> {
    let index = args
        .iter()
        .position(|token| !token.quoted && token.value.to_uppercase() == "VERSION")?;
    let value = args.get(index + 1)?;
    if !literal(Some(value)) || !VERSION.is_match(&value.value) {
        return None;
    }
    Some(json!({
        "kind": "cmake-minimum-required",
        "value": value.value,
        "line": value.line,
    }))
}

fn language_standard(args: &[Token]) -> Option<Value> {
    if args.len() != 2 {
        return None;
    }
    let variable = &args[0];
    let value = &args[1];
    if variable.quoted {
        return None;
    }
    let language = match variable.value.as_str() {
        "CMAKE_C_STANDARD" => "c",
        "CMAKE_CXX_STANDARD" => "cxx",
        _ => return None,
    };
    if !literal(Some(value)) || !LANGUAGE_STANDARD.is_match(&value.value) {
        return None;
    }
    Some(json!({
        "kind": "language-standard",
        "language": language,
        "value": value.value,
        "line": value.line,
    }))
}

fn compiler_check(args: &[Token]) -> Option<Value> {
    let words: Vec<&str> = args
        .iter()
        .map(|token| {
            if token.quoted {
                ""
            } else {
                token.value.as_str()
            }
        })
        .collect();
    if words.contains(&"OR") || words.contains(&"NOT") || !words.contains(&"AND") {
        return None;
    }
    for language in ["c", "cxx"] {
        let (id_name, version_name) = if language == "c" {
            ("CMAKE_C_COMPILER_ID", "CMAKE_C_COMPILER_VERSION")
        } else {
            ("CMAKE_CXX_COMPILER_ID", "CMAKE_CXX_COMPILER_VERSION")
        };
        let Some(id_index) = words.iter().position(|word| *word == id_name) else {
            continue;
        };
        let id_operator = words.get(id_index + 1).copied();
        let compiler = args.get(id_index + 2);
        if id_operator != Some("STREQUAL")
            || !literal(compiler)
            || compiler.is_none_or(|token| !token.quoted)
            || compiler.is_none_or(|token| !COMPILER_ID.is_match(&token.value))
        {
            continue;
        }
        let Some(version_index) = words.iter().position(|word| *word == version_name) else {
            continue;
        };
        let comparison = words.get(version_index + 1).copied();
        let value = args.get(version_index + 2);
        let allowed = [
            "VERSION_LESS",
            "VERSION_LESS_EQUAL",
            "VERSION_EQUAL",
            "VERSION_GREATER_EQUAL",
            "VERSION_GREATER",
        ];
        if comparison.is_none_or(|comparison| !allowed.contains(&comparison))
            || !literal(value)
            || value.is_none_or(|token| !VERSION.is_match(&token.value))
        {
            continue;
        }
        let compiler = compiler
            .map(|token| token.value.clone())
            .unwrap_or_default();
        let value = value.map(|token| token.value.clone()).unwrap_or_default();
        let line = args[version_index + 2].line;
        return Some(json!({
            "kind": "compiler-check",
            "language": language,
            "compiler": compiler,
            "comparison": comparison.unwrap_or_default(),
            "value": value,
            "line": line,
        }));
    }
    None
}

fn read_commands(contents: &str) -> Option<Vec<Vec<Token>>> {
    let text = contents
        .split('\n')
        .map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
                String::new()
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    CommandScanner::new(&text).scan()
}

pub fn parse_cmake_lists(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let Some(commands) = read_commands(contents) else {
        return Ok(Vec::new());
    };
    let mut declarations = Vec::new();
    for tokens in commands {
        let Some(head) = tokens.first() else {
            continue;
        };
        if head.quoted {
            continue;
        }
        let name = head.value.to_lowercase();
        let args = &tokens[1..];
        if name == "cmake_minimum_required" {
            if let Some(declaration) = cmake_minimum_required(args) {
                declarations.push(declaration);
            }
        } else if name == "set" {
            if let Some(declaration) = language_standard(args) {
                declarations.push(declaration);
            }
        } else if name == "if"
            && let Some(declaration) = compiler_check(args)
        {
            declarations.push(declaration);
        }
    }
    Ok(declarations)
}

#[allow(dead_code)]
fn tokens_value(tokens: &[Token]) -> Vec<Value> {
    tokens.iter().map(Token::to_value).collect()
}
