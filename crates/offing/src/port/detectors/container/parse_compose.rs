//! Port of `src/detectors/container/parse-compose.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::container::parse_image::{is_interpolated, parse_image_reference};
use crate::port::detectors::github_actions_matrix::{
    Node, NodeKind, Scalar, ScalarType, ScalarValue, map_get, parse_document,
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

fn has_local_build(service: &Node, tagged_offsets: &[usize]) -> bool {
    if !service.is_map() {
        return false;
    }
    let Some(build) = map_get(service, "build") else {
        return false;
    };
    match &build.kind {
        NodeKind::Scalar(scalar) => {
            if tagged_offsets.contains(&build.offset) {
                return !matches!(&scalar.value, ScalarValue::String(text) if text.is_empty());
            }
            match &scalar.value {
                ScalarValue::Null => false,
                ScalarValue::Bool(false) => false,
                ScalarValue::String(text) if text.is_empty() => false,
                _ => true,
            }
        }
        NodeKind::Map(_) => true,
        _ => false,
    }
}

fn skip_spaces(text: &str, from: usize) -> usize {
    let bytes = text.as_bytes();
    let mut index = from;
    while index < bytes.len() && matches!(bytes[index], b' ' | b'\t') {
        index += 1;
    }
    index
}

fn rest_is_empty_or_comment(rest: &str) -> bool {
    let trimmed = rest.trim_start_matches([' ', '\t']);
    trimmed.is_empty() || trimmed.starts_with('#')
}

fn find_mapping_colon(text: &str, start: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    let mut chars = text[start..].char_indices().peekable();
    while let Some((offset, character)) = chars.next() {
        let index = start + offset;
        if let Some(active) = quote {
            if active == '"' && character == '\\' {
                chars.next();
            } else if character == active {
                quote = None;
            }
            continue;
        }
        if character == '#'
            && text[..index]
                .chars()
                .next_back()
                .is_none_or(char::is_whitespace)
        {
            return None;
        }
        match character {
            '"' | '\'' => quote = Some(character),
            '[' | '{' => depth += 1,
            ']' | '}' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => match text[index + 1..].chars().next() {
                None => return Some(index),
                Some(next) if next == ' ' || next == '\t' => return Some(index),
                _ => {}
            },
            _ => {}
        }
    }
    None
}

fn is_seq_indicator_at(text: &str, col: usize) -> bool {
    let Some(rest) = text.get(col..) else {
        return false;
    };
    if !rest.starts_with('-') {
        return false;
    }
    match rest[1..].chars().next() {
        None => true,
        Some(character) => character == ' ' || character == '\t',
    }
}

fn line_node_start(line: &str, indent: usize) -> Option<(usize, usize)> {
    let rest = line.get(indent..)?;
    if rest.trim().is_empty() || rest.starts_with('#') {
        return None;
    }
    if is_seq_indicator_at(line, indent) {
        let item_col = skip_spaces(line, indent + 1);
        if rest_is_empty_or_comment(&line[item_col..]) {
            return None;
        }
        if let Some(colon) = find_mapping_colon(line, item_col) {
            let value_col = skip_spaces(line, colon + 1);
            return (!rest_is_empty_or_comment(&line[value_col..]))
                .then_some((value_col, item_col));
        }
        return Some((item_col, indent));
    }
    if let Some(colon) = find_mapping_colon(line, indent) {
        let value_col = skip_spaces(line, colon + 1);
        return (!rest_is_empty_or_comment(&line[value_col..])).then_some((value_col, indent));
    }
    Some((indent, indent))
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

fn strip_string_tag(
    cleaned: &mut [u8],
    line: &str,
    line_start: usize,
    value_col: usize,
    tagged_offsets: &mut Vec<usize>,
) -> usize {
    let Some((tag, end)) = parse_tag_token(line, value_col) else {
        return value_col;
    };
    if !tagged_string(tag) {
        return value_col;
    }
    let scalar_col = skip_spaces(line, end);
    if scalar_col >= line.len() {
        return value_col;
    }
    for byte in &mut cleaned[line_start + value_col..line_start + end] {
        *byte = b' ';
    }
    tagged_offsets.push(line_start + scalar_col);
    scalar_col
}

fn preprocess_image_tags(contents: &str) -> (String, Vec<usize>) {
    let mut cleaned = contents.as_bytes().to_vec();
    let mut tagged_offsets = Vec::new();
    let mut block_indent: Option<usize> = None;
    let mut line_start = 0usize;
    for raw_line in contents.split_inclusive('\n') {
        let line_end = line_start + raw_line.len();
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let indent = line.bytes().take_while(|byte| *byte == b' ').count();
        if let Some(active) = block_indent {
            if line.trim().is_empty() {
                line_start = line_end;
                continue;
            }
            if indent > active {
                line_start = line_end;
                continue;
            }
            block_indent = None;
        }
        if let Some((value_col, parent_indent)) = line_node_start(line, indent) {
            let scalar_col = strip_string_tag(
                &mut cleaned,
                line,
                line_start,
                value_col,
                &mut tagged_offsets,
            );
            if matches!(line.as_bytes().get(scalar_col), Some(b'|') | Some(b'>')) {
                block_indent = Some(parent_indent);
            }
        }
        line_start = line_end;
    }
    (
        String::from_utf8(cleaned).unwrap_or_default(),
        tagged_offsets,
    )
}

fn strip_plain_comment(text: &str) -> &str {
    let mut previous_whitespace = true;
    for (index, character) in text.char_indices() {
        if character == '#' && previous_whitespace {
            return &text[..index];
        }
        previous_whitespace = character.is_whitespace();
    }
    text
}

fn plain_scalar_text(contents: &str, offset: usize) -> Option<String> {
    let line = contents.get(offset..)?.split('\n').next()?;
    let line = line.strip_suffix('\r').unwrap_or(line);
    let line = strip_plain_comment(line);
    Some(crate::port::required::js_trim(line).to_owned())
}

fn image_scalar(
    contents: &str,
    node: &Node,
    scalar: &Scalar,
    tagged_string: bool,
) -> Option<String> {
    if tagged_string {
        if scalar.scalar_type == ScalarType::Plain
            && let Some(text) = plain_scalar_text(contents, node.offset)
        {
            return Some(text);
        }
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
    let (cleaned, tagged_offsets) = preprocess_image_tags(contents);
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
        if !service.value.is_map() || has_local_build(&service.value, &tagged_offsets) {
            continue;
        }
        let Some(image) = map_get(&service.value, "image") else {
            continue;
        };
        let Some(scalar) = image.scalar() else {
            continue;
        };
        let tagged_string = tagged_offsets.contains(&image.offset);
        if scalar.scalar_type == ScalarType::QuoteDouble
            && !double_quoted_scalar_valid(&cleaned[image.offset..])
        {
            return Vec::new();
        }
        let Some(raw) = image_scalar(contents, image, scalar, tagged_string) else {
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
    fn treats_string_tagged_build_values_as_non_empty_strings() {
        for contents in [
            "services:\n  db:\n    build: !!str false\n    image: postgres:16\n",
            "services:\n  db:\n    build: !!str null\n    image: postgres:16\n",
        ] {
            assert!(parse_compose(contents).unwrap().is_empty());
        }
        for contents in [
            "services:\n  db:\n    build: false\n    image: postgres:16\n",
            "services:\n  db:\n    build: null\n    image: postgres:16\n",
        ] {
            assert_eq!(
                parse_compose(contents).unwrap(),
                vec![ComposeDeclaration {
                    kind: "image".to_owned(),
                    value: "postgres:16".to_owned(),
                    line: 4,
                }]
            );
        }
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
        assert_eq!(
            parse_compose("services:\n  db:\n    image: !!str 03\n").unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "03".to_owned(),
                line: 3,
            }]
        );
        assert_eq!(
            parse_compose("services:\n  db:\n    'image': !!str 3\n").unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "3".to_owned(),
                line: 3,
            }]
        );
        assert_eq!(
            parse_compose(
                "x-notes: |\n  image: \"plain text\nservices:\n  db:\n    image: postgres:16\n"
            )
            .unwrap(),
            vec![ComposeDeclaration {
                kind: "image".to_owned(),
                value: "postgres:16".to_owned(),
                line: 5,
            }]
        );
    }
}
