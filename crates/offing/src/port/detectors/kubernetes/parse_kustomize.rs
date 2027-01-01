//! Port of `src/detectors/kubernetes/parse-kustomize.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::port::detectors::github_actions_matrix::{Node, ScalarType, ScalarValue};
use crate::port::detectors::kubernetes::api_version::{is_kind, split_api_version};
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::detectors::kubernetes::parse_helm::ApiDeclaration;
use crate::port::detectors::kubernetes::parse_manifest::read_api_declaration;
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_ENTRIES: usize = 5000;
pub const MAXIMUM_PATCH_BYTES: usize = 64 * 1024;
pub const MAXIMUM_PATH_LENGTH: usize = 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResourceReference {
    pub kind: String,
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KustomizeDeclaration {
    Api(ApiDeclaration),
    Resource(ResourceReference),
}

fn string_at(map: &Node, key: &str) -> Option<LiteralField> {
    let node = yaml::map_get_node(map, key)?;
    let scalar = node.scalar()?;
    let ScalarValue::String(raw) = &scalar.value else {
        return None;
    };
    if !matches!(
        scalar.scalar_type,
        ScalarType::Plain | ScalarType::QuoteDouble | ScalarType::QuoteSingle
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

#[derive(Clone, Debug, PartialEq)]
struct LiteralField {
    text: String,
    line: usize,
}

static HOST_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+/").expect("host path regex"));

fn is_local_path(value: &str) -> bool {
    let length = value.encode_utf16().count();
    if length == 0 || length > MAXIMUM_PATH_LENGTH {
        return false;
    }
    if value.contains("://") || value.contains("$(") || value.contains('?') || value.contains('\0')
    {
        return false;
    }
    if value.starts_with("git@") || value.starts_with('/') || value.contains('\\') {
        return false;
    }
    !HOST_PATH.is_match(value)
}

fn entries<'a>(map: &'a Node, key: &str) -> Vec<&'a Node> {
    let Some(node) = yaml::map_get_node(map, key) else {
        return Vec::new();
    };
    let Some(items) = node.seq_items() else {
        return Vec::new();
    };
    if items.len() <= MAXIMUM_ENTRIES {
        items.iter().collect()
    } else {
        Vec::new()
    }
}

fn read_target(target: Option<&Node>) -> Option<ApiDeclaration> {
    let target = target?;
    if !target.is_map() {
        return None;
    }
    let version = string_at(target, "version")?;
    let resource = string_at(target, "kind")?;
    let group = if yaml::map_has_key(target, "group") {
        string_at(target, "group")?
    } else {
        LiteralField {
            text: String::new(),
            line: 0,
        }
    };
    if !is_kind(&resource.text).unwrap_or(false) {
        return None;
    }
    let value = if group.text.is_empty() {
        version.text.clone()
    } else {
        format!("{}/{}", group.text, version.text)
    };
    let parts = split_api_version(&value).ok().flatten()?;
    let part_group = parts.get("group").and_then(serde_json::Value::as_str)?;
    let part_version = parts.get("version").and_then(serde_json::Value::as_str)?;
    if part_version != version.text {
        return None;
    }
    Some(ApiDeclaration {
        kind: "api".to_owned(),
        value,
        group: part_group.to_owned(),
        version: part_version.to_owned(),
        resource: resource.text,
        line: version.line,
        kind_line: resource.line,
    })
}

fn read_inline_patch(node: Option<&Node>) -> Option<ApiDeclaration> {
    let node = node?;
    let scalar = node.scalar()?;
    if scalar.scalar_type != ScalarType::BlockLiteral {
        return None;
    }
    let ScalarValue::String(raw) = &scalar.value else {
        return None;
    };
    if raw.starts_with(yaml::ALIAS_MARKER) || raw.len() > MAXIMUM_PATCH_BYTES {
        return None;
    }
    let header_line = node.line;
    let Ok(Some(document)) = yaml::parse_single(raw) else {
        return None;
    };
    if !document.contents.is_map() {
        return None;
    }
    let declaration = read_api_declaration(&document.contents)?;
    Some(ApiDeclaration {
        line: header_line + declaration.line,
        kind_line: header_line + declaration.kind_line,
        ..declaration
    })
}

fn is_kustomization(root: &Node) -> bool {
    let Some(kind_node) = yaml::map_get_node(root, "kind") else {
        return true;
    };
    let Some(scalar) = kind_node.scalar() else {
        return false;
    };
    matches!(
        &scalar.value,
        ScalarValue::String(text) if text == "Kustomization" || text == "Component"
    )
}

fn read_resources(root: &Node) -> Vec<ResourceReference> {
    let mut declarations = Vec::new();
    for item in entries(root, "resources") {
        let Some(scalar) = item.scalar() else {
            continue;
        };
        let ScalarValue::String(value) = &scalar.value else {
            continue;
        };
        if value.starts_with(yaml::ALIAS_MARKER) {
            continue;
        }
        let value = js_trim(value);
        if is_local_path(value) {
            declarations.push(ResourceReference {
                kind: "resource".to_owned(),
                value: value.to_owned(),
                line: item.line,
            });
        }
    }
    declarations
}

fn read_patches(root: &Node) -> Vec<ApiDeclaration> {
    let mut declarations = Vec::new();
    for key in ["patches", "patchesJson6902"] {
        for item in entries(root, key) {
            if !item.is_map() {
                continue;
            }
            if let Some(target) = read_target(yaml::map_get_node(item, "target")) {
                declarations.push(target);
            }
            if let Some(inline) = read_inline_patch(yaml::map_get_node(item, "patch")) {
                declarations.push(inline);
            }
        }
    }
    for item in entries(root, "patchesStrategicMerge") {
        if let Some(inline) = read_inline_patch(Some(item)) {
            declarations.push(inline);
        }
    }
    declarations
}

/// Parse kustomization declarations without file, network, or process I/O.
pub fn parse_kustomization(contents: &str) -> Vec<KustomizeDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return Vec::new();
    };
    let root = &document.contents;
    if !root.is_map() || yaml::has_alias(root) || !is_kustomization(root) {
        return Vec::new();
    }
    let mut declarations: Vec<KustomizeDeclaration> = read_resources(root)
        .into_iter()
        .map(KustomizeDeclaration::Resource)
        .collect();
    declarations.extend(
        read_patches(root)
            .into_iter()
            .map(KustomizeDeclaration::Api),
    );
    declarations.sort_by_key(|declaration| match declaration {
        KustomizeDeclaration::Api(api) => api.line,
        KustomizeDeclaration::Resource(resource) => resource.line,
    });
    declarations
}
