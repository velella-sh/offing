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

fn image_scalar(node: &Node) -> Option<String> {
    let NodeKind::Scalar(scalar) = &node.kind else {
        return None;
    };
    let ScalarValue::String(text) = &scalar.value else {
        return None;
    };
    let text = text.as_str();
    if let Some(rest) = text.strip_prefix("!!str") {
        if !rest.is_empty() && !rest.chars().next().is_some_and(char::is_whitespace) {
            return Some(text.to_owned());
        }
        let value = rest.trim_start();
        if value.is_empty() {
            return None;
        }
        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            return serde_json::from_str::<String>(value).ok();
        }
        if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
            return Some(value[1..value.len() - 1].replace("''", "'"));
        }
        return Some(value.to_owned());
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
    }
}
