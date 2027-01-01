//! Port of `src/detectors/terraform/parse-terraform.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::port::detectors::terraform::hcl::{
    MAXIMUM_DECLARATIONS, MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH, direct_blocks, heredoc_end,
    is_heredoc_start, prepare_hcl, string_attributes,
};
use crate::port::required::js_trim;

pub use crate::port::detectors::terraform::hcl::MAXIMUM_INPUT_BYTES as MAXIMUM_FILE_BYTES;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerraformDeclaration {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub value: String,
    pub line: usize,
}

/// Parse `required_version` and `required_providers` constraints from a `*.tf` file.
pub fn parse_terraform_file(contents: &str) -> Vec<TerraformDeclaration> {
    let Some(hcl) = prepare_hcl(contents) else {
        return Vec::new();
    };
    let mut declarations = Vec::new();
    for block in direct_blocks(&hcl, 0, hcl.masked.len()) {
        if block.name != "terraform" || !js_trim(&block.header).is_empty() {
            continue;
        }
        for attribute in string_attributes(&hcl, block.body_start, block.body_end) {
            if attribute.name == "required_version" {
                declarations.push(TerraformDeclaration {
                    kind: "required_version".to_owned(),
                    provider: None,
                    source: None,
                    value: attribute.value,
                    line: attribute.line,
                });
            }
        }
        for providers in direct_blocks(&hcl, block.body_start, block.body_end) {
            if providers.name != "required_providers" || !js_trim(&providers.header).is_empty() {
                continue;
            }
            for provider in direct_blocks(&hcl, providers.body_start, providers.body_end) {
                if js_trim(&provider.header) != "=" {
                    continue;
                }
                let attributes = string_attributes(&hcl, provider.body_start, provider.body_end);
                let source = attributes
                    .iter()
                    .find(|attribute| attribute.name == "source")
                    .map(|attribute| attribute.value.clone());
                let Some(version) = attributes
                    .iter()
                    .find(|attribute| attribute.name == "version")
                else {
                    continue;
                };
                declarations.push(TerraformDeclaration {
                    kind: "provider_version".to_owned(),
                    provider: Some(provider.name),
                    source,
                    value: version.value.clone(),
                    line: version.line,
                });
            }
        }
        if declarations.len() > MAXIMUM_DECLARATIONS {
            declarations.truncate(MAXIMUM_DECLARATIONS);
            return declarations;
        }
    }
    declarations
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerraformInterpolationOnlyDeclaration {
    pub kind: String,
    pub context: String,
    pub expression: String,
    pub value: String,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerraformLegacyFunctionDeclaration {
    pub kind: String,
    pub name: String,
    pub arguments: Vec<String>,
    pub one_line: bool,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TerraformLegacyDeclaration {
    InterpolationOnly(TerraformInterpolationOnlyDeclaration),
    LegacyFunction(TerraformLegacyFunctionDeclaration),
}

struct LineStarts {
    starts: Vec<usize>,
    source: String,
}

impl LineStarts {
    fn new(text: &str) -> Self {
        let mut starts = vec![0usize];
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                starts.push(index + 1);
            }
        }
        Self {
            starts,
            source: text.to_owned(),
        }
    }

    fn position_at(&self, byte_offset: usize) -> (usize, usize) {
        let mut low = 0usize;
        let mut high = self.starts.len() - 1;
        while low < high {
            let middle = (low + high).div_ceil(2);
            if self.starts[middle] <= byte_offset {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let start = self.starts[low];
        let column = self.source[start..byte_offset.min(self.source.len())]
            .encode_utf16()
            .count()
            + 1;
        (low + 1, column)
    }
}

fn utf16_offset(text: &str, byte_offset: usize) -> usize {
    let end = byte_offset.min(text.len());
    let mut end = end;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].encode_utf16().count()
}

fn char_at(text: &str, index: usize) -> Option<char> {
    text.get(index..).and_then(|rest| rest.chars().next())
}

fn is_identifier_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_'
}

fn is_identifier_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_' || character == '-'
}

fn is_call_start(masked: &str, index: usize) -> bool {
    index == 0
        || !masked[..index]
            .chars()
            .next_back()
            .is_some_and(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | ':' | '-')
            })
}

fn closing_brace(text: &str, open: usize) -> Option<usize> {
    if open > text.len() || !text.is_char_boundary(open) {
        return None;
    }
    let bytes = text.as_bytes();
    let mut depth = 0i64;
    let mut index = open;
    while index < bytes.len() {
        let character = text[index..].chars().next()?;
        if character == '"' {
            let mut end = index + 1;
            while end < bytes.len() && bytes[end] != b'"' {
                if bytes[end] == b'\\' {
                    end += 1;
                    let next = text.get(end..)?.chars().next()?;
                    end += next.len_utf8();
                } else {
                    let next = text.get(end..)?.chars().next()?;
                    end += next.len_utf8();
                }
            }
            if end >= bytes.len() {
                return None;
            }
            index = end + 1;
            continue;
        }
        if character == '{' {
            depth += 1;
        } else if character == '}' {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
        index += character.len_utf8();
    }
    None
}

fn string_end(text: &str, open: usize) -> Option<usize> {
    if open >= text.len() || text.as_bytes().get(open) != Some(&b'"') {
        return None;
    }
    let bytes = text.as_bytes();
    let mut index = open + 1;
    while index < bytes.len() {
        let character = text[index..].chars().next()?;
        if character == '\n' {
            return None;
        }
        if character == '\\' {
            let escaped_start = index + 1;
            if escaped_start >= bytes.len() {
                return None;
            }
            let escaped = text.get(escaped_start..)?.chars().next()?;
            index = escaped_start + escaped.len_utf8();
            continue;
        }
        if character == '"' {
            return Some(index);
        }
        if (character == '$' || character == '%') && bytes.get(index + 1) == Some(&b'{') {
            let previous_same = text[..index]
                .chars()
                .next_back()
                .is_some_and(|previous| previous == character);
            if !previous_same {
                let close = closing_brace(text, index + 1)?;
                index = close + 1;
                continue;
            }
        }
        index += character.len_utf8();
    }
    None
}

enum OpaqueSkip {
    Code,
    Skip(usize),
    Unterminated,
}

fn skip_opaque(text: &str, index: usize) -> OpaqueSkip {
    let Some(character) = char_at(text, index) else {
        return OpaqueSkip::Code;
    };
    if character == '"' {
        return match string_end(text, index) {
            Some(end) => OpaqueSkip::Skip(end),
            None => OpaqueSkip::Unterminated,
        };
    }
    if character == '#' || (character == '/' && text.as_bytes().get(index + 1) == Some(&b'/')) {
        return match text[index..].find('\n') {
            Some(offset) => OpaqueSkip::Skip(index + offset),
            None => OpaqueSkip::Unterminated,
        };
    }
    if character == '/' && text.as_bytes().get(index + 1) == Some(&b'*') {
        return match text.get(index + 2..).and_then(|rest| rest.find("*/")) {
            Some(offset) => OpaqueSkip::Skip(index + 2 + offset + 1),
            None => OpaqueSkip::Unterminated,
        };
    }
    OpaqueSkip::Code
}

struct CallScan {
    close: usize,
    commas: Vec<usize>,
}

fn scan_call(text: &str, open: usize) -> Option<CallScan> {
    let mut depth = 0i64;
    let mut commas = Vec::new();
    let mut index = open;
    let bytes = text.as_bytes();
    while index < bytes.len() {
        match skip_opaque(text, index) {
            OpaqueSkip::Unterminated => return None,
            OpaqueSkip::Skip(end) => {
                index = end + 1;
                continue;
            }
            OpaqueSkip::Code => {}
        }
        let character = char_at(text, index)?;
        if character == '(' {
            depth += 1;
        } else if character == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(CallScan {
                    close: index,
                    commas,
                });
            }
        } else if character == ',' && depth == 1 {
            commas.push(index);
        }
        index += character.len_utf8();
    }
    None
}

static TYPE_CONSTRAINT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:list|map|set|object|tuple)\s*\(").expect("type constraint regex")
});

fn is_type_constraint(args: &[String]) -> bool {
    if args.len() != 1 {
        return false;
    }
    let argument = js_trim(&args[0]);
    matches!(argument, "any" | "bool" | "number" | "string") || TYPE_CONSTRAINT.is_match(argument)
}

fn interpolation_expression(contents: &str) -> Option<String> {
    if contents.contains("%{") || contents.contains('\\') {
        return None;
    }
    if !contents.starts_with("${") {
        return None;
    }
    let close = closing_brace(contents, 1)?;
    if close != contents.len() - 1 {
        return None;
    }
    let expression = js_trim(&contents[2..close]);
    if expression.is_empty() {
        None
    } else {
        Some(expression.to_owned())
    }
}

fn skip_blanks(text: &str, index: isize, direction: isize) -> isize {
    let bytes = text.as_bytes();
    let mut position = index;
    while position >= 0
        && (position as usize) < bytes.len()
        && matches!(bytes[position as usize], b' ' | b'\t')
    {
        position += direction;
    }
    position
}

fn is_key_context(text: &str, close: usize) -> bool {
    let after = skip_blanks(text, close as isize + 1, 1);
    let bytes = text.as_bytes();
    after >= 0
        && (after as usize) < bytes.len()
        && bytes[after as usize] == b'='
        && bytes.get(after as usize + 1) != Some(&b'=')
}

fn is_label_context(text: &str, open: usize, close: usize) -> bool {
    let before = skip_blanks(text, open as isize - 1, -1);
    if before < 0 {
        return false;
    }
    let Some(previous) = char_at(text, before as usize) else {
        return false;
    };
    if !(is_identifier_part(previous) || previous == '"') {
        return false;
    }
    let next = skip_blanks(text, close as isize + 1, 1);
    if next < 0 || (next as usize) >= text.len() {
        return false;
    }
    matches!(char_at(text, next as usize), Some('{') | Some('"'))
}

fn string_context(text: &str, open: usize, close: usize) -> &'static str {
    if is_key_context(text, close) {
        "key"
    } else if is_label_context(text, open, close) {
        "label"
    } else {
        "value"
    }
}

fn read_string(
    text: &str,
    open: usize,
    close: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) {
    let contents = &text[open + 1..close];
    if let Some(expression) = interpolation_expression(contents) {
        let (line, column) = starts.position_at(open);
        found.push(TerraformLegacyDeclaration::InterpolationOnly(
            TerraformInterpolationOnlyDeclaration {
                kind: "interpolation_only".to_owned(),
                context: string_context(text, open, close).to_owned(),
                expression,
                value: text[open..=close].to_owned(),
                start: utf16_offset(text, open),
                end: utf16_offset(text, close + 1),
                line,
                column,
            },
        ));
    }
}

fn read_call(
    text: &str,
    open: usize,
    name_start: usize,
    name: &str,
    base: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) {
    let Some(call) = scan_call(text, open) else {
        return;
    };
    let mut args = Vec::new();
    let mut from = open + 1;
    for comma in &call.commas {
        args.push(js_trim(&text[from..*comma]).to_owned());
        from = *comma + 1;
    }
    args.push(js_trim(&text[from..call.close]).to_owned());
    if args.last().is_some_and(|argument| argument.is_empty()) {
        args.pop();
    }
    if args.iter().any(|argument| argument.is_empty()) {
        return;
    }
    if is_type_constraint(&args) {
        return;
    }
    let (line, column) = starts.position_at(base + name_start);
    found.push(TerraformLegacyDeclaration::LegacyFunction(
        TerraformLegacyFunctionDeclaration {
            kind: "legacy_function".to_owned(),
            name: name.to_owned(),
            arguments: args,
            one_line: !text[name_start..=call.close].contains('\n'),
            start: utf16_offset(&starts.source, base + name_start),
            end: utf16_offset(&starts.source, base + call.close + 1),
            line,
            column,
        },
    ));
}

fn read_template(
    contents: &str,
    base: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) {
    let mut index = 0usize;
    let bytes = contents.as_bytes();
    while index + 1 < bytes.len() && found.len() < MAXIMUM_DECLARATIONS {
        let Some(character) = char_at(contents, index) else {
            break;
        };
        if (character == '$' || character == '%') && bytes[index + 1] == b'{' {
            let previous_same = index > 0
                && contents[..index]
                    .chars()
                    .next_back()
                    .is_some_and(|previous| previous == character);
            if previous_same {
                index += 2;
                continue;
            }
            let Some(close) = closing_brace(contents, index + 1) else {
                return;
            };
            read_expression(&contents[index + 2..close], base + index + 2, starts, found);
            index = close + 1;
        } else {
            index += character.len_utf8();
        }
    }
}

fn read_name(
    text: &str,
    index: usize,
    base: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) -> usize {
    let mut name_end = index + 1;
    while let Some(character) = char_at(text, name_end) {
        if !is_identifier_part(character) {
            break;
        }
        name_end += character.len_utf8();
    }
    let name = &text[index..name_end];
    if (name == "list" || name == "map")
        && char_at(text, name_end) == Some('(')
        && is_call_start(text, index)
    {
        read_call(text, name_end, index, name, base, starts, found);
    }
    name_end
}

fn read_expression(
    expression: &str,
    base: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) {
    let mut index = 0usize;
    while index < expression.len() && found.len() < MAXIMUM_DECLARATIONS {
        let Some(character) = char_at(expression, index) else {
            break;
        };
        if character == '"' {
            let Some(close) = string_end(expression, index) else {
                return;
            };
            read_template(
                &expression[index + 1..close],
                base + index + 1,
                starts,
                found,
            );
            index = close + 1;
        } else if is_identifier_start(character) {
            index = read_name(expression, index, base, starts, found);
        } else {
            index += character.len_utf8();
        }
    }
}

fn read_token(
    text: &str,
    index: usize,
    base: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) -> Option<usize> {
    let character = char_at(text, index)?;
    if character == '"' {
        let close = string_end(text, index)?;
        read_string(text, index, close, starts, found);
        read_template(&text[index + 1..close], base + index + 1, starts, found);
        return Some(close + 1);
    }
    if character == '#' || (character == '/' && text.as_bytes().get(index + 1) == Some(&b'/')) {
        return text[index..].find('\n').map(|offset| index + offset + 1);
    }
    if character == '/' && text.as_bytes().get(index + 1) == Some(&b'*') {
        return text
            .get(index + 2..)
            .and_then(|rest| rest.find("*/"))
            .map(|offset| index + 2 + offset + 2);
    }
    if is_heredoc_start(text, index) {
        return heredoc_end(text, index);
    }
    if is_identifier_start(character) {
        return Some(read_name(text, index, base, starts, found));
    }
    Some(index + character.len_utf8())
}

fn read_code(
    text: &str,
    base: usize,
    starts: &LineStarts,
    found: &mut Vec<TerraformLegacyDeclaration>,
) {
    let mut index = 0usize;
    while index < text.len() && found.len() < MAXIMUM_DECLARATIONS {
        let Some(next) = read_token(text, index, base, starts, found) else {
            return;
        };
        index = next;
    }
}

fn prepare_legacy(contents: &str) -> Option<String> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return None;
    }
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    Some(
        normalized
            .split('\n')
            .map(|line| {
                if line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
                    " ".repeat(line.encode_utf16().count())
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Parse interpolation-only strings and removed `list()` / `map()` calls from a `*.tf` file.
pub fn parse_terraform_legacy(contents: &str) -> Vec<TerraformLegacyDeclaration> {
    let Some(text) = prepare_legacy(contents) else {
        return Vec::new();
    };
    let starts = LineStarts::new(&text);
    let mut found = Vec::new();
    read_code(&text, 0, &starts, &mut found);
    found.truncate(MAXIMUM_DECLARATIONS);
    found
}
