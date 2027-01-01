//! Port of `src/usage/ruby-invocations.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::required::{CoreResult, JsError};
use crate::port::usage::support::{regex, trim, utf16_index, utf16_len};

pub const RUBY_MAX_LINE: usize = 4096;
const RUBY_MAX_INVOCATIONS: usize = 10_000;
const RUBY_MAX_REFERENCE: usize = 200;
const RUBY_DEF_LOOKBEHIND: usize = 32;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RubyLiteral {
    pub value: String,
    /// UTF-16 end offset of the literal (the baseline's `end`).
    pub end: usize,
    pub column: f64,
    pub interpolated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RubyKind {
    Require,
    Load,
    Gem,
    Autoload,
    RequireRelative,
}

impl RubyKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "require" => Some(Self::Require),
            "load" => Some(Self::Load),
            "gem" => Some(Self::Gem),
            "autoload" => Some(Self::Autoload),
            "require_relative" => Some(Self::RequireRelative),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Require => "require",
            Self::Load => "load",
            Self::Gem => "gem",
            Self::Autoload => "autoload",
            Self::RequireRelative => "require_relative",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RubyArgument {
    Literal { value: String, column: f64 },
    Dynamic,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RubyInvocation {
    pub kind: RubyKind,
    pub line: f64,
    pub keyword_column: f64,
    pub reference: String,
    pub argument: RubyArgument,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RubyScanSkip {
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RubyInvocationScan {
    pub invocations: Vec<RubyInvocation>,
    pub skips: Vec<RubyScanSkip>,
}

#[derive(Default)]
pub struct RubyScanState {
    pub invocations: Vec<RubyInvocation>,
    pub skips: Vec<RubyScanSkip>,
    pub cap_reached: bool,
}

fn units_of(line: &str) -> Vec<u16> {
    line.encode_utf16().collect()
}

fn slice_utf16_units(units: &[u16], start: usize, end: usize) -> String {
    let start = start.min(units.len());
    let end = end.min(units.len());
    if start >= end {
        return String::new();
    }
    String::from_utf16_lossy(&units[start..end])
}

fn slice_utf16(text: &str, start: usize, end: usize) -> String {
    slice_utf16_units(&units_of(text), start, end)
}

fn char_at_units(units: &[u16], index: usize) -> Option<char> {
    let unit = *units.get(index)?;
    if (0xd800..=0xdbff).contains(&unit)
        && let Some(low) = units.get(index + 1)
        && (0xdc00..=0xdfff).contains(low)
    {
        return char::decode_utf16([unit, *low]).next().and_then(Result::ok);
    }
    char::from_u32(unit as u32)
}

fn unit_at(text: &str, index: usize) -> Option<u16> {
    text.encode_utf16().nth(index)
}

fn is_js_whitespace(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

/// The closing delimiter for a percent-literal opener.
pub fn ruby_closer(delimiter: &str) -> Option<String> {
    match delimiter {
        "(" => return Some(")".to_owned()),
        "[" => return Some("]".to_owned()),
        "{" => return Some("}".to_owned()),
        "<" => return Some(">".to_owned()),
        _ => {}
    }
    if delimiter.chars().any(|character| {
        !(character.is_ascii_alphanumeric() || character == '_' || is_js_whitespace(character))
    }) {
        Some(delimiter.to_owned())
    } else {
        None
    }
}

fn read_quoted_ruby_literal_units(units: &[u16], start: usize, quote: char) -> Option<RubyLiteral> {
    let mut value = String::new();
    let mut escaped = false;
    let mut index = start + 1;
    while index < units.len() {
        let character = char_at_units(units, index);
        if escaped {
            if let Some(character) = character {
                value.push(character);
            }
            escaped = false;
            index += 1;
            continue;
        }
        if character == Some('\\') {
            escaped = true;
            index += 1;
            continue;
        }
        if quote == '"' && character == Some('#') && units.get(index + 1) == Some(&(b'{' as u16)) {
            return Some(RubyLiteral {
                value,
                end: units.len(),
                column: (start + 2) as f64,
                interpolated: true,
            });
        }
        if character == Some(quote) {
            return Some(RubyLiteral {
                value,
                end: index + 1,
                column: (start + 2) as f64,
                interpolated: false,
            });
        }
        if let Some(character) = character {
            value.push(character);
        }
        index += 1;
    }
    None
}

/// A quoted string starting at `start` (UTF-16 index), which holds the opening quote.
pub fn read_quoted_ruby_literal(line: &str, start: usize, quoted: &str) -> Option<RubyLiteral> {
    let quote = quoted.chars().next()?;
    read_quoted_ruby_literal_units(&units_of(line), start, quote)
}

fn delimiter_matches(character: Option<char>, delimiter: &str) -> bool {
    let mut chars = delimiter.chars();
    matches!((character, chars.next(), chars.next()), (Some(left), Some(right), None) if left == right)
}

fn scan_ruby_percent_body_units(
    units: &[u16],
    cursor: usize,
    delimiter: &str,
    closer: &str,
    interpolating: bool,
) -> Option<RubyLiteral> {
    let paired = closer != delimiter;
    let mut depth = 1usize;
    let mut value = String::new();
    let mut index = cursor + 1;
    while index < units.len() {
        let character = char_at_units(units, index);
        if character == Some('\\') && index + 1 < units.len() {
            if let Some(escaped) = char_at_units(units, index + 1) {
                value.push(escaped);
            }
            index += 1;
            index += 1;
            continue;
        }
        if interpolating && character == Some('#') && units.get(index + 1) == Some(&(b'{' as u16)) {
            return Some(RubyLiteral {
                value,
                end: units.len(),
                column: (cursor + 2) as f64,
                interpolated: true,
            });
        }
        if paired && delimiter_matches(character, delimiter) {
            depth += 1;
            if let Some(character) = character {
                value.push(character);
            }
            index += 1;
            continue;
        }
        if delimiter_matches(character, closer) {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(RubyLiteral {
                    value,
                    end: index + 1,
                    column: (cursor + 2) as f64,
                    interpolated: false,
                });
            }
        }
        if let Some(character) = character {
            value.push(character);
        }
        index += 1;
    }
    None
}

/// The body of a percent literal whose opening delimiter is at `cursor` (UTF-16 index).
pub fn scan_ruby_percent_body(
    line: &str,
    cursor: usize,
    delimiter: &str,
    closer: &str,
    interpolating: bool,
) -> Option<RubyLiteral> {
    scan_ruby_percent_body_units(&units_of(line), cursor, delimiter, closer, interpolating)
}

fn read_ruby_literal_units(units: &[u16], start: usize) -> Option<RubyLiteral> {
    let quoted = char_at_units(units, start)?;
    if quoted == '\'' || quoted == '"' {
        return read_quoted_ruby_literal_units(units, start, quoted);
    }
    if quoted != '%' {
        return None;
    }
    let mut cursor = start + 1;
    let marker = char_at_units(units, cursor);
    let mut literal_type = String::new();
    if let Some(marker) = marker
        && matches!(marker, 'q' | 'Q' | 'w' | 'W' | 'r' | 's' | 'x' | 'i' | 'I')
    {
        literal_type.push(marker);
        cursor += 1;
    }
    let delimiter = char_at_units(units, cursor)?;
    let delimiter = delimiter.to_string();
    let closer = ruby_closer(&delimiter)?;
    if !matches!(literal_type.as_str(), "" | "q" | "Q" | "s") {
        return None;
    }
    let interpolating = literal_type.is_empty() || literal_type == "Q";
    scan_ruby_percent_body_units(units, cursor, &delimiter, &closer, interpolating)
}

/// A single-line string literal starting at `start` (UTF-16 index).
pub fn read_ruby_literal(line: &str, start: usize) -> Option<RubyLiteral> {
    read_ruby_literal_units(&units_of(line), start)
}

pub fn is_ruby_kind(value: &str) -> bool {
    RubyKind::parse(value).is_some()
}

/// True when `next`, the first character after the keyword and blanks, can begin an argument.
pub fn ruby_argument_starts(line: &str, cursor: usize, next: Option<&str>) -> bool {
    let Some(next) = next else {
        return false;
    };
    if matches!(next, "." | "," | "}" | ")" | ";") {
        return false;
    }
    if next == "=" && unit_at(line, cursor + 1) != Some(b'=' as u16) {
        return false;
    }
    next.chars().any(|character| {
        character.is_ascii_alphabetic()
            || matches!(character, '_' | '$' | '@' | '\'' | '"' | '%' | '/' | '(')
    })
}

fn ruby_keyword_is_call_units(
    line: &str,
    masked_units: &[u16],
    index: usize,
    keyword_length: usize,
) -> bool {
    let before = if index > 0 {
        masked_units.get(index - 1).copied()
    } else {
        None
    };
    if matches!(
        before,
        Some(unit)
            if unit == b':' as u16 || unit == b'@' as u16 || unit == b'$' as u16
    ) {
        return false;
    }
    let had_space = matches!(
        unit_at(line, index + keyword_length),
        Some(unit) if unit == b' ' as u16 || unit == b'\t' as u16
    );
    let line_units = units_of(line);
    let cursor = skip_blanks_units(&line_units, index + keyword_length);
    let next_unit = line_units.get(cursor).copied();
    if next_unit == Some(b':' as u16) {
        return had_space;
    }
    let next = char_at_units(&line_units, cursor).map(|character| character.to_string());
    ruby_argument_starts(line, cursor, next.as_deref())
}

/// True when the keyword at `index` is a real call site, not a hash key or bare assignment.
pub fn ruby_keyword_is_call(line: &str, masked: &str, index: usize, keyword_length: usize) -> bool {
    ruby_keyword_is_call_units(line, &units_of(masked), index, keyword_length)
}

static METHOD_DEFINITION: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?:^|\s)def\s+(?:self\s*\.\s*|(?:::)?Kernel\s*\.\s*)?$")
        .expect("valid method definition regex")
});

fn ruby_keyword_is_method_definition_units(masked_units: &[u16], index: usize) -> bool {
    let start = index.saturating_sub(RUBY_DEF_LOOKBEHIND);
    let window = slice_utf16_units(masked_units, start, index);
    METHOD_DEFINITION.is_match(&window).unwrap_or(false)
}

/// True when `def` appears immediately before the match within a short look-behind window.
pub fn ruby_keyword_is_method_definition(masked: &str, index: usize) -> bool {
    ruby_keyword_is_method_definition_units(&units_of(masked), index)
}

fn skip_blanks_units(units: &[u16], from: usize) -> usize {
    let mut cursor = from;
    while matches!(
        units.get(cursor),
        Some(unit) if *unit == b' ' as u16 || *unit == b'\t' as u16
    ) {
        cursor += 1;
    }
    cursor
}

pub fn skip_blanks(line: &str, from: usize) -> usize {
    skip_blanks_units(&units_of(line), from)
}

pub fn long_line_skip(line: &str, line_number: f64) -> RubyScanSkip {
    RubyScanSkip {
        line: line_number,
        column: 1.0,
        reference: trim(&slice_utf16(line, 0, RUBY_MAX_REFERENCE)).to_owned(),
        reason: format!("line longer than {RUBY_MAX_LINE} characters"),
    }
}

fn ruby_argument_units(units: &[u16], kind: RubyKind, from: usize) -> RubyArgument {
    let mut cursor = skip_blanks_units(units, from);
    if units.get(cursor) == Some(&(b'(' as u16)) {
        cursor = skip_blanks_units(units, cursor + 1);
    }
    if kind == RubyKind::Autoload {
        let Some(colon) = units.get(cursor).copied() else {
            return RubyArgument::Dynamic;
        };
        if colon != b':' as u16 {
            return RubyArgument::Dynamic;
        }
        let Some(first) = units.get(cursor + 1).copied() else {
            return RubyArgument::Dynamic;
        };
        let first_ok = {
            let byte = first as u32;
            byte < 128 && {
                let value = byte as u8;
                value.is_ascii_alphabetic() || value == b'_'
            }
        };
        if !first_ok {
            return RubyArgument::Dynamic;
        }
        let mut end = cursor + 2;
        while end < units.len() {
            let unit = units[end] as u32;
            if unit < 128 && {
                let value = unit as u8;
                value.is_ascii_alphanumeric() || value == b'_'
            } {
                end += 1;
            } else {
                break;
            }
        }
        let symbol_length = end - cursor;
        cursor = skip_blanks_units(units, cursor + symbol_length);
        if units.get(cursor) != Some(&(b',' as u16)) {
            return RubyArgument::Dynamic;
        }
        cursor = skip_blanks_units(units, cursor + 1);
    }
    let literal = read_ruby_literal_units(units, cursor);
    let after = skip_blanks_units(
        units,
        literal
            .as_ref()
            .map(|literal| literal.end)
            .unwrap_or(cursor),
    );
    let transformed = literal.as_ref().is_some_and(|literal| {
        literal.interpolated
            || matches!(
                units.get(after),
                Some(unit)
                    if *unit == b'+' as u16
                        || *unit == b'\\' as u16
                        || *unit == b'.' as u16
            )
    });
    match literal {
        Some(literal) if !transformed => RubyArgument::Literal {
            value: literal.value,
            column: literal.column,
        },
        _ => RubyArgument::Dynamic,
    }
}

/// The argument that follows a keyword ending at `from` (UTF-16 index).
pub fn ruby_argument(line: &str, kind: RubyKind, from: usize) -> RubyArgument {
    let units = units_of(line);
    ruby_argument_units(&units, kind, from)
}

static INVOCATION_HINT: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?:^|[^A-Za-z0-9_.:])(?:(?:::)?Kernel\s*\.\s*)?(?:require_relative|require|load|gem|autoload)(?![A-Za-z0-9_])")
        .expect("valid invocation hint regex")
});

static KEYWORD: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?<![A-Za-z0-9_.:])(?:(?:::)?Kernel\s*\.\s*)?(require_relative|require|load|gem|autoload)(?![A-Za-z0-9_])")
        .expect("valid keyword regex")
});

fn scan_ruby_line_units(
    line: &str,
    line_units: &[u16],
    masked_units: &[u16],
    line_number: f64,
    state: &mut RubyScanState,
) -> CoreResult<()> {
    if line_units.len() > RUBY_MAX_LINE || masked_units.len() > RUBY_MAX_LINE {
        if INVOCATION_HINT.is_match(line).unwrap_or(false) {
            state.skips.push(long_line_skip(line, line_number));
        }
        return Ok(());
    }
    let masked = String::from_utf16_lossy(masked_units);
    for captured in KEYWORD.captures_iter(&masked) {
        let captured =
            captured.map_err(|error| JsError::syntax_error(format!("invalid regex: {error}")))?;
        let Some(whole) = captured.get(0) else {
            continue;
        };
        let Some(kind_match) = captured.get(1) else {
            continue;
        };
        let Some(kind) = RubyKind::parse(kind_match.as_str()) else {
            continue;
        };
        let match_index = utf16_index(&masked, whole.start());
        let keyword_length = utf16_len(whole.as_str());
        if ruby_keyword_is_method_definition_units(masked_units, match_index) {
            continue;
        }
        if !ruby_keyword_is_call_units(line, masked_units, match_index, keyword_length) {
            continue;
        }
        let reference = trim(&slice_utf16_units(
            line_units,
            match_index,
            match_index + RUBY_MAX_REFERENCE,
        ))
        .to_owned();
        let column = (match_index + 1) as f64;
        if state.cap_reached || state.invocations.len() >= RUBY_MAX_INVOCATIONS {
            state.cap_reached = true;
            state.skips.push(RubyScanSkip {
                line: line_number,
                column,
                reference,
                reason: format!("more than {RUBY_MAX_INVOCATIONS} invocations in this repository"),
            });
            continue;
        }
        let argument = ruby_argument_units(line_units, kind, match_index + keyword_length);
        state.invocations.push(RubyInvocation {
            kind,
            line: line_number,
            keyword_column: column,
            reference,
            argument,
        });
    }
    Ok(())
}

pub fn scan_ruby_line(
    line: &str,
    masked: &str,
    line_number: f64,
    state: &mut RubyScanState,
) -> CoreResult<()> {
    let line_units = units_of(line);
    let masked_units = units_of(masked);
    scan_ruby_line_units(line, &line_units, &masked_units, line_number, state)
}

pub fn ruby_invocations(
    lines: &[String],
    masked_lines: &[String],
) -> CoreResult<RubyInvocationScan> {
    let mut state = RubyScanState::default();
    for (index, masked) in masked_lines.iter().enumerate() {
        let line = lines.get(index).map(String::as_str).unwrap_or("");
        let line_units = units_of(line);
        let masked_units = units_of(masked);
        scan_ruby_line_units(
            line,
            &line_units,
            &masked_units,
            (index + 1) as f64,
            &mut state,
        )?;
    }
    Ok(RubyInvocationScan {
        invocations: state.invocations,
        skips: state.skips,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_ruby_literals_and_percent_literals() {
        let literal = read_ruby_literal("x = 'hello'", 4).unwrap();
        assert_eq!(literal.value, "hello");
        assert_eq!(literal.end, 11);
        assert_eq!(literal.column, 6.0);
        assert!(read_ruby_literal("x = %w[a b]", 4).is_none());
        let percent = read_ruby_literal("x = %q[a b]", 4).unwrap();
        assert_eq!(percent.value, "a b");
        assert!(!percent.interpolated);
        let dynamic = ruby_argument("require 'a' + b", RubyKind::Require, 7);
        assert_eq!(dynamic, RubyArgument::Dynamic);
    }

    #[test]
    fn skips_method_definitions_and_receivers() {
        let scan = ruby_invocations(
            &[
                "def require(name); end".to_owned(),
                "JSON.load 'x'".to_owned(),
                "require 'json'".to_owned(),
            ],
            &[
                "def require(name); end".to_owned(),
                "JSON.load '   '".to_owned(),
                "require '    '".to_owned(),
            ],
        )
        .unwrap();
        assert_eq!(scan.invocations.len(), 1);
        assert_eq!(scan.invocations[0].kind, RubyKind::Require);
        assert_eq!(scan.invocations[0].line, 3.0);
        assert_eq!(
            scan.invocations[0].argument,
            RubyArgument::Literal {
                value: "json".to_owned(),
                column: 10.0
            }
        );
    }

    #[test]
    fn serializes_argument_shapes_like_the_baseline() {
        let argument = serde_json::to_value(RubyArgument::Dynamic).unwrap();
        assert_eq!(argument, serde_json::json!({"kind": "dynamic"}));
        let invocation = serde_json::to_value(RubyInvocation {
            kind: RubyKind::RequireRelative,
            line: 1.0,
            keyword_column: 2.0,
            reference: "require_relative 'x'".to_owned(),
            argument: RubyArgument::Literal {
                value: "x".to_owned(),
                column: 19.0,
            },
        })
        .unwrap();
        assert_eq!(invocation["kind"], "require_relative");
        assert_eq!(invocation["keywordColumn"], 2.0);
        assert!(invocation.get("keyword_column").is_none());
    }

    #[test]
    fn handles_non_ascii_columns() {
        let scan = ruby_invocations(
            &["é = 1; require 'x'".to_owned()],
            &["é = 1; require ' '".to_owned()],
        )
        .unwrap();
        assert_eq!(scan.invocations.len(), 1);
        assert_eq!(scan.invocations[0].keyword_column, 8.0);
    }
}
