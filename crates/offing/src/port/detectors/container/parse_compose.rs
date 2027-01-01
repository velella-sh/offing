//! Port of `src/detectors/container/parse-compose.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::container::parse_image::{is_interpolated, parse_image_reference};
use crate::port::detectors::github_actions_matrix::{
    Node, NodeKind, ScalarValue, map_get, parse_document,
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

fn image_value_start(line: &str) -> Option<usize> {
    let indent = line.bytes().take_while(|byte| *byte == b' ').count();
    let rest = &line[indent..];
    let after = rest.strip_prefix("image")?;
    let colon = after.find(':')?;
    if after[..colon]
        .bytes()
        .any(|byte| !matches!(byte, b' ' | b'\t'))
    {
        return None;
    }
    let mut col = indent + 5 + colon + 1;
    let bytes = line.as_bytes();
    while col < bytes.len() && matches!(bytes[col], b' ' | b'\t') {
        col += 1;
    }
    Some(col)
}

fn parse_tag_token(line: &str, start: usize) -> Option<(&str, usize)> {
    let rest = line.get(start..)?;
    if !rest.starts_with('!') {
        return None;
    }
    let end_rel = if rest.starts_with("!<") {
        rest.find('>')? + 1
    } else {
        rest[1..]
            .char_indices()
            .find(|(_, character)| character.is_whitespace())
            .map(|(index, _)| index + 1)
            .unwrap_or(rest.len())
    };
    if end_rel <= 1 {
        return None;
    }
    let end = start + end_rel;
    let tail = line.get(end..)?;
    if !tail.is_empty() && !tail.chars().next().is_some_and(char::is_whitespace) {
        return None;
    }
    Some((&rest[..end_rel], end))
}

fn tagged_string(tag: &str) -> bool {
    tag == "!!str"
        || tag == "!<tag:yaml.org,2002:str>"
        || (!tag.starts_with("!!") && !tag.starts_with("!<"))
}

fn double_quoted_scalar_valid(text: &str) -> bool {
    if !text.starts_with('"') {
        return true;
    }
    let mut index = 1usize;
    while index < text.len() {
        let character = text[index..].chars().next().unwrap();
        index += character.len_utf8();
        if character == '"' {
            return true;
        }
        if character != '\\' {
            continue;
        }
        let Some(escaped) = text[index..].chars().next() else {
            return false;
        };
        index += escaped.len_utf8();
        match escaped {
            '0' | 'a' | 'b' | 't' | 'n' | 'v' | 'f' | 'r' | 'e' | ' ' | '"' | '/' | '\\' | 'N'
            | '_' | 'L' | 'P' | '\n' => {}
            '\r' => {
                if text[index..].starts_with('\n') {
                    index += 1;
                }
            }
            'x' | 'u' | 'U' => {
                let length = match escaped {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let Some(hex) = text.get(index..index + length) else {
                    return false;
                };
                if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return false;
                }
                index += length;
            }
            _ => return false,
        }
    }
    false
}

fn preprocess_image_tags(contents: &str) -> (String, Vec<usize>, bool) {
    let mut cleaned = contents.as_bytes().to_vec();
    let mut tagged_offsets = Vec::new();
    let mut invalid = false;
    let mut block_indent: Option<usize> = None;
    let mut line_start = 0usize;
    for raw_line in contents.split_inclusive('\n') {
        let line_end = line_start + raw_line.len();
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(indent) = block_indent {
            if line.trim().is_empty() {
                line_start = line_end;
                continue;
            }
            let current = line.bytes().take_while(|byte| *byte == b' ').count();
            if current > indent {
                line_start = line_end;
                continue;
            }
            block_indent = None;
        }
        if let Some(mut col) = image_value_start(line) {
            let indent = line.bytes().take_while(|byte| *byte == b' ').count();
            if line.as_bytes().get(col) == Some(&b'!')
                && let Some((tag, end)) = parse_tag_token(line, col)
                && tagged_string(tag)
            {
                let mut scalar_col = end;
                while line
                    .as_bytes()
                    .get(scalar_col)
                    .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
                {
                    scalar_col += 1;
                }
                if scalar_col < line.len() {
                    tagged_offsets.push(line_start + scalar_col);
                    for byte in &mut cleaned[line_start + col..line_start + end] {
                        *byte = b' ';
                    }
                    col = scalar_col;
                }
            }
            let rest = &line[col..];
            if rest.starts_with('|') || rest.starts_with('>') {
                block_indent = Some(indent);
            }
            if rest.starts_with('"') && !double_quoted_scalar_valid(&contents[line_start + col..]) {
                invalid = true;
            }
        }
        line_start = line_end;
    }
    (
        String::from_utf8(cleaned).unwrap_or_default(),
        tagged_offsets,
        invalid,
    )
}

fn image_scalar(node: &Node, tagged_string: bool) -> Option<String> {
    let NodeKind::Scalar(scalar) = &node.kind else {
        return None;
    };
    if tagged_string {
        return Some(scalar.value.as_js_string());
    }
    let ScalarValue::String(text) = &scalar.value else {
        return None;
    };
    Some(text.clone())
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
    let (cleaned, tagged_offsets, invalid) = preprocess_image_tags(contents);
    if invalid {
        return Vec::new();
    }
    let Some(document) = parse_document(&cleaned) else {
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
        let tagged_string = tagged_offsets.contains(&image.offset);
        let Some(raw) = image_scalar(image, tagged_string) else {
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

    #[test]
    fn validates_tagged_scalars_and_reads_block_and_custom_tags() {
        assert!(
            parse_compose("services:\n  db:\n    image: !!str \"node:\\18\"\n")
                .unwrap()
                .is_empty()
        );
        assert!(
            parse_compose("services:\n  db:\n    image: !!str \"node\\q:18\"\n")
                .unwrap()
                .is_empty()
        );
        for contents in [
            "services:\n  db:\n    image: !!str |-\n      node:18\n",
            "services:\n  db:\n    image: !custom node:18\n",
            "services:\n  db:\n    image: !!str \"node:\\\n      18\"\n",
        ] {
            assert_eq!(
                parse_compose(contents).unwrap(),
                vec![ComposeDeclaration {
                    kind: "image".to_owned(),
                    value: "node:18".to_owned(),
                    line: 3,
                }]
            );
        }
    }
}
