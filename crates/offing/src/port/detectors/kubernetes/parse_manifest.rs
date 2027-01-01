//! Port of `src/detectors/kubernetes/parse-manifest.ts`.

use serde_json::Value;

use crate::port::detectors::github_actions_matrix::{Node, ScalarType, ScalarValue};
use crate::port::detectors::kubernetes::api_version::{is_kind, split_api_version};
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::detectors::kubernetes::parse_helm::ApiDeclaration;
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_DOCUMENTS: usize = 500;

#[derive(Clone, Debug, PartialEq)]
pub struct LiteralField {
    pub text: String,
    pub line: usize,
}

/// Read a literal string scalar (plain or quoted) at a key of a mapping.
pub fn literal(map: &Node, key: &str) -> Option<LiteralField> {
    let node = yaml::map_get_node(map, key)?;
    let scalar = node.scalar()?;
    let ScalarValue::String(raw) = &scalar.value else {
        return None;
    };
    if matches!(
        scalar.scalar_type,
        ScalarType::BlockLiteral | ScalarType::BlockFolded
    ) {
        return None;
    }
    if raw.starts_with(yaml::ALIAS_MARKER) {
        return None;
    }
    Some(LiteralField {
        text: js_trim(raw).to_owned(),
        line: node.line,
    })
}

/// Read a declaration from a mapping's own `apiVersion` and `kind`.
pub fn read_api_declaration(map: &Node) -> Option<ApiDeclaration> {
    if !map.is_map() {
        return None;
    }
    let api_version = literal(map, "apiVersion")?;
    let resource = literal(map, "kind")?;
    if !is_kind(&resource.text).unwrap_or(false) {
        return None;
    }
    let parts = split_api_version(&api_version.text).ok().flatten()?;
    let group = parts.get("group").and_then(Value::as_str)?.to_owned();
    let version = parts.get("version").and_then(Value::as_str)?.to_owned();
    Some(ApiDeclaration {
        kind: "api".to_owned(),
        value: api_version.text,
        group,
        version,
        resource: resource.text,
        line: api_version.line,
        kind_line: resource.line,
    })
}

fn process_map(map: &Node, declarations: &mut Vec<ApiDeclaration>, depth: usize) {
    if depth > 10 {
        return;
    }
    if let Some(declaration) = read_api_declaration(map) {
        declarations.push(declaration);
    }
    if let Some(resource) = literal(map, "kind")
        && resource.text == "List"
        && let Some(items) = yaml::map_get_node(map, "items").and_then(Node::seq_items)
    {
        for item in items {
            if item.is_map() {
                process_map(item, declarations, depth + 1);
            }
        }
    }
}

/// Parse Kubernetes manifest declarations without file, network, or process I/O.
pub fn parse_manifest(contents: &str) -> Vec<ApiDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let documents = yaml::parse_all(contents);
    if documents.len() > MAXIMUM_DOCUMENTS {
        return Vec::new();
    }
    if documents.iter().any(Result::is_err) {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    for document in documents.into_iter().flatten() {
        if !document.contents.is_map() || yaml::has_alias(&document.contents) {
            continue;
        }
        process_map(&document.contents, &mut declarations, 0);
    }
    declarations
}
