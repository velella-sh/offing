//! Port of `src/detectors/serverless/parse-tf.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub const MAXIMUM_DECLARATIONS: usize = 5000;

const RESOURCE_TYPES: &[&str] = &[
    "aws_lambda_function",
    "azurerm_linux_function_app",
    "azurerm_windows_function_app",
    "google_cloudfunctions_function",
    "google_cloudfunctions2_function",
];

const STACK_KEYS: &[&str] = &[
    "node_version",
    "python_version",
    "java_version",
    "powershell_core_version",
    "dotnet_version",
];

fn stack_for_key(key: &str) -> Option<&'static str> {
    match key {
        "node_version" => Some("node"),
        "python_version" => Some("python"),
        "java_version" => Some("java"),
        "powershell_core_version" => Some("powershell"),
        "dotnet_version" => Some("dotnet"),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuntimeDeclaration {
    pub value: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
}

static RESOURCE_KEYWORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bresource\b").expect("resource keyword regex"));
static HEREDOC_OPENER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^<<-?([A-Za-z_][A-Za-z0-9_]*)").expect("serverless heredoc regex")
});

fn blank_non_newlines(text: &str) -> String {
    let mut out = String::new();
    for character in text.chars() {
        if character == '\n' {
            out.push('\n');
        } else {
            for _ in 0..character.len_utf8() {
                out.push(' ');
            }
        }
    }
    out
}

fn mask_hcl(source: &str) -> Option<String> {
    let bytes = source.as_bytes();
    let mut out = String::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if source[index..].starts_with("/*") {
            let end = source[index + 2..].find("*/")?;
            let stop = index + 2 + end + 2;
            out.push_str(&blank_non_newlines(&source[index..stop]));
            index = stop;
            continue;
        }
        if source[index..].starts_with("//") || bytes[index] == b'#' {
            let stop = source[index..]
                .find('\n')
                .map(|offset| index + offset)
                .unwrap_or(source.len());
            out.push_str(&blank_non_newlines(&source[index..stop]));
            index = stop;
            continue;
        }
        if source[index..].starts_with("<<")
            && let Some(captures) = HEREDOC_OPENER.captures(&source[index..])
        {
            let marker = captures.get(1)?.as_str();
            let matched = captures.get(0)?.as_str().len();
            let body_start = index + matched;
            let closer = Regex::new(&format!(r"\n[\t ]*{}\b", regex::escape(marker))).ok()?;
            let found = closer.find(&source[body_start..])?;
            let stop = body_start + found.start() + found.as_str().len();
            out.push_str(&blank_non_newlines(&source[index..stop]));
            index = stop;
            continue;
        }
        if bytes[index] == b'"' {
            let mut position = index + 1;
            while position < bytes.len() && bytes[position] != b'"' {
                position += if bytes[position] == b'\\' { 2 } else { 1 };
            }
            if position >= bytes.len() {
                return None;
            }
            out.push_str(&blank_non_newlines(&source[index..=position]));
            index = position + 1;
            continue;
        }
        let plain_start = index;
        while index < bytes.len() {
            let character = source[index..].chars().next()?;
            if character == '#' || character == '"' {
                break;
            }
            if character == '/' && matches!(bytes.get(index + 1), Some(b'/') | Some(b'*')) {
                break;
            }
            if character == '<' && source[index..].starts_with("<<") {
                break;
            }
            index += character.len_utf8();
        }
        if index > plain_start {
            out.push_str(&source[plain_start..index]);
        } else {
            let character = source[index..].chars().next()?;
            index += character.len_utf8();
        }
    }
    Some(out)
}

fn blank_overlong_lines(original: &str, masked: &str) -> String {
    original
        .split('\n')
        .zip(masked.split('\n'))
        .map(|(original_line, masked_line)| {
            if original_line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
                " ".repeat(masked_line.len())
            } else {
                masked_line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn line_at(text: &str, offset: usize) -> usize {
    let mut line = 1usize;
    for (index, byte) in text.bytes().enumerate() {
        if index >= offset {
            break;
        }
        if byte == b'\n' {
            line += 1;
        }
    }
    line
}

fn is_word_char(character: Option<char>) -> bool {
    character.is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn block_body(masked: &str, open_brace: usize) -> Option<(usize, usize)> {
    let mut depth = 1i64;
    let bytes = masked.as_bytes();
    let mut index = open_brace + 1;
    while index < bytes.len() {
        if bytes[index] == b'{' {
            depth += 1;
        } else if bytes[index] == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some((open_brace + 1, index));
            }
        }
        index += 1;
    }
    None
}

fn direct_blocks(masked: &str, start: usize, end: usize, name: &str) -> Vec<(usize, usize)> {
    let opener = match Regex::new(&format!(r"^{}\s*\{{", regex::escape(name))) {
        Ok(regex) => regex,
        Err(_) => return Vec::new(),
    };
    let mut blocks = Vec::new();
    let mut depth = 0i64;
    let mut index = start;
    while index < end {
        let Some(character) = masked[index..].chars().next() else {
            break;
        };
        if character == '{' {
            depth += 1;
            index += 1;
            continue;
        }
        if character == '}' {
            depth -= 1;
            index += 1;
            continue;
        }
        let previous = if index > 0 {
            masked[..index].chars().next_back()
        } else {
            None
        };
        if depth == 0
            && !is_word_char(previous)
            && let Some(opened) = opener.find(&masked[index..])
            && opened.start() == 0
        {
            let open_brace = index + opened.as_str().len() - 1;
            if open_brace >= end {
                break;
            }
            if let Some(body) = block_body(masked, open_brace)
                && body.1 <= end
            {
                blocks.push(body);
                index = body.1 + 1;
                continue;
            }
        }
        index += character.len_utf8();
    }
    blocks
}

fn skip_spaces(source: &str, index: usize) -> usize {
    let bytes = source.as_bytes();
    let mut position = index;
    while position < bytes.len() && matches!(bytes[position], b' ' | b'\t' | b'\r' | b'\n') {
        position += 1;
    }
    position
}

struct Quoted {
    value: String,
    end: usize,
    start: usize,
}

fn read_quoted(source: &str, index: usize) -> Option<Quoted> {
    if source.as_bytes().get(index) != Some(&b'"') {
        return None;
    }
    let mut position = index + 1;
    let mut value = String::new();
    while position < source.len() {
        let character = source[position..].chars().next()?;
        if character == '\n' {
            return None;
        }
        if character == '\\' {
            if position + 1 >= source.len() {
                return None;
            }
            let escaped = source[position + 1..].chars().next()?;
            value.push(escaped);
            position += 1 + escaped.len_utf8();
            continue;
        }
        if character == '"' {
            return Some(Quoted {
                value,
                end: position + 1,
                start: index,
            });
        }
        value.push(character);
        position += character.len_utf8();
    }
    None
}

struct ResourceHeader {
    resource_type: String,
    open_brace: usize,
}

fn resource_header(source: &str, after_keyword: usize) -> Option<ResourceHeader> {
    let mut index = skip_spaces(source, after_keyword);
    let resource_type = read_quoted(source, index)?;
    if resource_type.value.is_empty() {
        return None;
    }
    index = skip_spaces(source, resource_type.end);
    let name = read_quoted(source, index)?;
    index = skip_spaces(source, name.end);
    if source.as_bytes().get(index) != Some(&b'{') {
        return None;
    }
    Some(ResourceHeader {
        resource_type: resource_type.value,
        open_brace: index,
    })
}

fn read_literal(source: &str, equals_offset: usize) -> Option<RuntimeDeclaration> {
    let index = skip_spaces(source, equals_offset + 1);
    let quoted = read_quoted(source, index)?;
    if quoted.value.is_empty()
        || quoted.value.encode_utf16().count() > MAXIMUM_LINE_LENGTH
        || quoted.value.contains("${")
        || quoted.value.contains("%{")
        || quoted.value.contains('$')
    {
        return None;
    }
    Some(RuntimeDeclaration {
        value: quoted.value,
        line: line_at(source, quoted.start),
        platform: None,
        stack: None,
    })
}

fn collect_direct_attributes(
    source: &str,
    masked: &str,
    start: usize,
    end: usize,
    keys: &[&str],
    declarations: &mut Vec<RuntimeDeclaration>,
) {
    let patterns: Vec<Regex> = keys
        .iter()
        .map(|key| Regex::new(&format!(r"^{}\s*=", regex::escape(key))))
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_default();
    let mut depth = 0i64;
    let mut index = start;
    while index < end {
        let Some(character) = masked[index..].chars().next() else {
            break;
        };
        if character == '{' {
            depth += 1;
            index += 1;
            continue;
        }
        if character == '}' {
            depth -= 1;
            index += 1;
            continue;
        }
        let previous = if index > 0 {
            masked[..index].chars().next_back()
        } else {
            None
        };
        if depth != 0 || is_word_char(previous) {
            index += character.len_utf8();
            continue;
        }
        let mut matched = false;
        for (position, key) in keys.iter().enumerate() {
            let Some(pattern) = patterns.get(position) else {
                continue;
            };
            let Some(found) = pattern.find(&masked[index..]) else {
                continue;
            };
            if found.start() != 0 {
                continue;
            }
            if declarations.len() >= MAXIMUM_DECLARATIONS {
                return;
            }
            let length = found.as_str().len();
            let equals = index + length - 1;
            if equals >= end {
                return;
            }
            if let Some(mut declaration) = read_literal(source, equals) {
                if let Some(stack) = stack_for_key(key) {
                    declaration.stack = Some(stack.to_owned());
                }
                declarations.push(declaration);
            }
            index += length;
            matched = true;
            break;
        }
        if !matched {
            index += character.len_utf8();
        }
    }
}

fn platform_of(resource_type: &str) -> Option<&'static str> {
    if resource_type == "aws_lambda_function" {
        return Some("aws");
    }
    if resource_type.starts_with("google_") {
        return Some("gcp");
    }
    None
}

fn collect_build_config_attributes(
    contents: &str,
    masked: &str,
    start: usize,
    end: usize,
    declarations: &mut Vec<RuntimeDeclaration>,
) {
    for block in direct_blocks(masked, start, end, "build_config") {
        collect_direct_attributes(
            contents,
            masked,
            block.0,
            block.1,
            &["runtime"],
            declarations,
        );
    }
}

fn collect_stack_attributes(
    contents: &str,
    masked: &str,
    start: usize,
    end: usize,
    declarations: &mut Vec<RuntimeDeclaration>,
) {
    for site_config in direct_blocks(masked, start, end, "site_config") {
        for stack in direct_blocks(masked, site_config.0, site_config.1, "application_stack") {
            collect_direct_attributes(contents, masked, stack.0, stack.1, STACK_KEYS, declarations);
        }
    }
}

fn collect_resource_attributes(
    contents: &str,
    masked: &str,
    resource_type: &str,
    start: usize,
    end: usize,
    declarations: &mut Vec<RuntimeDeclaration>,
) {
    if resource_type == "google_cloudfunctions2_function" {
        collect_build_config_attributes(contents, masked, start, end, declarations);
    } else if resource_type == "aws_lambda_function"
        || resource_type == "google_cloudfunctions_function"
    {
        collect_direct_attributes(contents, masked, start, end, &["runtime"], declarations);
    } else {
        collect_stack_attributes(contents, masked, start, end, declarations);
    }
}

/// Parse Terraform serverless runtime declarations without file, network, or process I/O.
pub fn parse_tf(contents: &str) -> Vec<RuntimeDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Some(masked_raw) = mask_hcl(contents) else {
        return Vec::new();
    };
    let masked = blank_overlong_lines(contents, &masked_raw);
    let mut declarations = Vec::new();
    for keyword in RESOURCE_KEYWORD.find_iter(&masked) {
        let Some(header) = resource_header(contents, keyword.end()) else {
            continue;
        };
        if !RESOURCE_TYPES.contains(&header.resource_type.as_str()) {
            continue;
        }
        let Some(body) = block_body(&masked, header.open_brace) else {
            return Vec::new();
        };
        let first = declarations.len();
        collect_resource_attributes(
            contents,
            &masked,
            &header.resource_type,
            body.0,
            body.1,
            &mut declarations,
        );
        if let Some(platform) = platform_of(&header.resource_type) {
            for declaration in &mut declarations[first..] {
                declaration.platform = Some(platform.to_owned());
            }
        }
        if declarations.len() >= MAXIMUM_DECLARATIONS {
            break;
        }
    }
    declarations
}
