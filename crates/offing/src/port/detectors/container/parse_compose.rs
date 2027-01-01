//! Port of `src/detectors/container/parse-compose.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::container::parse_image::{is_interpolated, parse_image_reference};
use crate::port::detectors::github_actions_matrix::{
    Node, NodeKind, ScalarType, ScalarValue, map_get, parse_document,
};
use crate::port::required::CoreResult;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComposeDeclaration {
    pub kind: String,
    pub value: String,
    pub line: usize,
}

fn has_aliases(node: &Node) -> bool {
    match &node.kind {
        NodeKind::Alias(_) => true,
        NodeKind::Map(entries) => entries
            .iter()
            .any(|entry| has_aliases(&entry.key) || has_aliases(&entry.value)),
        NodeKind::Seq(items) => items.iter().any(has_aliases),
        NodeKind::Scalar(_) => false,
    }
}

fn has_local_build(service: &Node) -> bool {
    if !service.is_map() {
        return false;
    }
    let Some(build) = map_get(service, "build") else {
        return false;
    };
    match &build.kind {
        NodeKind::Scalar(scalar) => match &scalar.value {
            ScalarValue::Null => false,
            ScalarValue::Bool(false) => false,
            ScalarValue::String(text) if text.is_empty() => false,
            _ => true,
        },
        NodeKind::Map(_) => true,
        _ => false,
    }
}

fn decode_double_quoted_tag_value(text: &str) -> Option<String> {
    if !text.starts_with('"') {
        return None;
    }
    let mut index = 1usize;
    let mut value = String::new();
    while index < text.len() {
        let character = text[index..].chars().next()?;
        if character == '"' {
            return text[index + 1..].trim().is_empty().then_some(value);
        }
        if character == '\\' {
            index += 1;
            let escaped = text[index..].chars().next()?;
            index += escaped.len_utf8();
            match escaped {
                '0' => value.push('\0'),
                'a' => value.push('\u{0007}'),
                'b' => value.push('\u{0008}'),
                't' | '\t' => value.push('\t'),
                'n' => value.push('\n'),
                'v' => value.push('\u{000b}'),
                'f' => value.push('\u{000c}'),
                'r' => value.push('\r'),
                'e' => value.push('\u{001b}'),
                ' ' => value.push(' '),
                '"' => value.push('"'),
                '/' => value.push('/'),
                '\\' => value.push('\\'),
                'N' => value.push('\u{0085}'),
                '_' => value.push('\u{00a0}'),
                'L' => value.push('\u{2028}'),
                'P' => value.push('\u{2029}'),
                'x' | 'u' | 'U' => {
                    let length = match escaped {
                        'x' => 2,
                        'u' => 4,
                        _ => 8,
                    };
                    let hex = text.get(index..index + length)?;
                    let code = u32::from_str_radix(hex, 16).ok()?;
                    index += length;
                    value.push(char::from_u32(code)?);
                }
                other => value.push(other),
            }
            continue;
        }
        value.push(character);
        index += character.len_utf8();
    }
    None
}

fn decode_single_quoted_tag_value(text: &str) -> Option<String> {
    if !text.starts_with('\'') {
        return None;
    }
    let mut index = 1usize;
    let mut value = String::new();
    while index < text.len() {
        let character = text[index..].chars().next()?;
        if character == '\'' {
            if text[index + 1..].starts_with('\'') {
                value.push('\'');
                index += 2;
                continue;
            }
            return text[index + 1..].trim().is_empty().then_some(value);
        }
        value.push(character);
        index += character.len_utf8();
    }
    None
}

fn tagged_string_scalar(text: &str) -> Option<Option<String>> {
    if !text.starts_with('!') {
        return None;
    }
    let (tag, remainder) = if let Some(verbatim) = text.strip_prefix("!<") {
        let end = verbatim.find('>')?;
        let tag = &text[..end + 3];
        let remainder = &verbatim[end + 1..];
        (tag, remainder)
    } else {
        let end = text.find(char::is_whitespace).unwrap_or(text.len());
        (&text[..end], &text[end..])
    };
    if !remainder.is_empty() && !remainder.chars().next().is_some_and(char::is_whitespace) {
        return None;
    }
    if tag != "!!str" && tag != "!<tag:yaml.org,2002:str>" {
        return Some(None);
    }
    let content = remainder.trim_start();
    if content.is_empty() {
        return Some(None);
    }
    let decoded = if content.starts_with('"') {
        decode_double_quoted_tag_value(content)
    } else if content.starts_with('\'') {
        decode_single_quoted_tag_value(content)
    } else {
        Some(content.to_owned())
    };
    Some(decoded)
}

fn image_scalar(node: &Node) -> Option<String> {
    let NodeKind::Scalar(scalar) = &node.kind else {
        return None;
    };
    let ScalarValue::String(text) = &scalar.value else {
        return None;
    };
    let text = text.as_str();
    if scalar.scalar_type == ScalarType::Plain
        && let Some(tagged) = tagged_string_scalar(text)
    {
        return tagged;
    }
    Some(text.to_owned())
}

/// Parse service image declarations without file, network, or process I/O.
pub fn parse_compose(contents: &str) -> CoreResult<Vec<ComposeDeclaration>> {
    let result = parse_compose_inner(contents);
    Ok(result)
}

fn parse_compose_inner(contents: &str) -> Vec<ComposeDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() || has_aliases(&document.contents) {
        return Vec::new();
    }
    let Some(services) = map_get(&document.contents, "services") else {
        return Vec::new();
    };
    if !services.is_map() {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for service in services.map_entries().unwrap_or(&[]) {
        if !service.value.is_map() || has_local_build(&service.value) {
            continue;
        }
        let Some(image) = map_get(&service.value, "image") else {
            continue;
        };
        let Some(raw) = image_scalar(image) else {
            continue;
        };
        let value = crate::port::required::js_trim(&raw).to_owned();
        let line = image.line;
        if is_interpolated(&value).unwrap_or(false) {
            declarations.push(ComposeDeclaration {
                kind: "dynamic".to_owned(),
                value,
                line,
            });
        } else if parse_image_reference(&value).ok().flatten().is_some() {
            declarations.push(ComposeDeclaration {
                kind: "image".to_owned(),
                value,
                line,
            });
        }
    }
    declarations
}

pub fn declaration_json(declarations: &[ComposeDeclaration]) -> Value {
    serde_json::to_value(declarations).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_services_and_skips_local_builds() {
        let contents =
            "services:\n  web:\n    build: .\n    image: node:16\n  db:\n    image: postgres:11\n";
        assert_eq!(
            parse_compose(contents).unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "postgres:11".to_owned(),
                line: 6,
            }]
        );
    }

    #[test]
    fn reads_string_tag_values_with_the_scalar_line() {
        let contents = "services:\n  db:\n    image: !!str 3\n";
        assert_eq!(
            parse_compose(contents).unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "3".to_owned(),
                line: 3,
            }]
        );
        assert_eq!(
            parse_compose("services:\n  db:\n    image: !<tag:yaml.org,2002:str> 3\n").unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "3".to_owned(),
                line: 3,
            }]
        );
        assert_eq!(
            parse_compose("services:\n  db:\n    image: !!str \"node\\x3a18\"\n").unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "node:18".to_owned(),
                line: 3,
            }]
        );
    }

    #[test]
    fn keeps_tag_like_literal_text_in_quoted_and_block_scalars() {
        assert!(
            parse_compose("services:\n  db:\n    image: \"!!str 3\"\n")
                .unwrap()
                .is_empty()
        );
        assert!(
            parse_compose("services:\n  db:\n    image: |-\n      !!str 3\n")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            parse_compose("services:\n  db:\n    image: \"!!str ${IMAGE}\"\n").unwrap(),
            vec![ComposeDeclaration {
                kind: "dynamic".to_owned(),
                value: "!!str ${IMAGE}".to_owned(),
                line: 3,
            }]
        );
    }
}
