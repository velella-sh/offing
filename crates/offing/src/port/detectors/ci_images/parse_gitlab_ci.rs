//! Port of `src/detectors/ci-images/parse-gitlab-ci.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::kubernetes::index::yaml;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitlabImageReference {
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitlabUnclassifiedReference {
    pub value: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitlabReference {
    pub value: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitlabCiParseResult {
    pub declarations: Vec<GitlabImageReference>,
    pub unclassified: Vec<GitlabUnclassifiedReference>,
}

impl GitlabCiParseResult {
    pub fn empty() -> Self {
        Self {
            declarations: Vec::new(),
            unclassified: Vec::new(),
        }
    }
}

fn scalar_string(node: &Node) -> Option<&str> {
    match &node.scalar()?.value {
        ScalarValue::String(text) if !yaml::is_alias_scalar(node) => Some(text),
        _ => None,
    }
}

fn add_reference(value: &str, line: usize, references: &mut Vec<GitlabImageReference>) {
    if value.encode_utf16().count() <= MAXIMUM_LINE_LENGTH {
        references.push(GitlabImageReference {
            value: value.to_owned(),
            line,
        });
    }
}

fn collect_image(node: Option<&Node>, references: &mut Vec<GitlabImageReference>) {
    let Some(node) = node else { return };
    if node.is_map() {
        collect_image(yaml::map_get_node(node, "name"), references);
        return;
    }
    let Some(scalar) = node.scalar() else { return };
    let ScalarValue::String(value) = &scalar.value else {
        return;
    };
    if yaml::is_alias_scalar(node) {
        return;
    }
    add_reference(value, node.line, references);
}

fn collect_services(node: Option<&Node>, references: &mut Vec<GitlabImageReference>) {
    let Some(node) = node else { return };
    if let Some(scalar) = node.scalar() {
        if let ScalarValue::String(value) = &scalar.value
            && !yaml::is_alias_scalar(node)
        {
            add_reference(value, node.line, references);
        }
        return;
    }
    let items: Vec<&Node> = if let Some(items) = node.seq_items() {
        items.iter().collect()
    } else if let Some(entries) = node.map_entries() {
        entries.iter().map(|entry| &entry.value).collect()
    } else {
        return;
    };
    for item in items {
        if item.scalar().is_some() {
            if let Some(scalar) = item.scalar()
                && let ScalarValue::String(value) = &scalar.value
                && !yaml::is_alias_scalar(item)
            {
                add_reference(value, item.line, references);
            }
        } else if item.is_map() {
            collect_image(yaml::map_get_node(item, "name"), references);
        }
    }
}

fn collect_pool(node: Option<&Node>, references: &mut Vec<GitlabImageReference>) {
    let Some(node) = node else { return };
    if !node.is_map() {
        return;
    }
    collect_image(yaml::map_get_node(node, "image"), references);
    collect_services(yaml::map_get_node(node, "services"), references);
}

fn classify(value: &str) -> Option<&'static str> {
    if value.contains('$') || value.contains("<<") {
        return Some("dynamic");
    }
    if value == "latest" || value.ends_with("-latest") || value.ends_with(":latest") {
        return Some("floating");
    }
    None
}

/// Pure, bounded parser for GitLab CI image and service references.
pub fn parse_gitlab_ci(contents: &str) -> GitlabCiParseResult {
    let mut result = GitlabCiParseResult::empty();
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return result;
    }
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return result;
    };
    if !document.contents.is_map() {
        return result;
    }
    let root = &document.contents;
    let mut references = Vec::new();
    collect_image(yaml::map_get_node(root, "image"), &mut references);
    collect_pool(yaml::map_get_node(root, "default"), &mut references);
    collect_services(yaml::map_get_node(root, "services"), &mut references);
    if let Some(entries) = root.map_entries() {
        for item in entries {
            let Some(key) = scalar_string(&item.key) else {
                continue;
            };
            if [
                "image",
                "services",
                "stages",
                "variables",
                "workflow",
                "include",
                "default",
            ]
            .contains(&key)
            {
                continue;
            }
            if !item.value.is_map() {
                continue;
            }
            collect_image(yaml::map_get_node(&item.value, "image"), &mut references);
            collect_pool(yaml::map_get_node(&item.value, "default"), &mut references);
            collect_services(yaml::map_get_node(&item.value, "services"), &mut references);
        }
    }
    for reference in references {
        if let Some(reason) = classify(&reference.value) {
            result.unclassified.push(GitlabUnclassifiedReference {
                value: reference.value,
                line: reference.line,
                reason: reason.to_owned(),
            });
        } else {
            result.declarations.push(reference);
        }
    }
    result
}

/// Every located reference, judged or not.
pub fn gitlab_references(contents: &str) -> Vec<GitlabReference> {
    let parsed = parse_gitlab_ci(contents);
    let mut all: Vec<GitlabReference> = parsed
        .declarations
        .into_iter()
        .map(|item| GitlabReference {
            value: item.value,
            line: item.line,
            reason: None,
        })
        .collect();
    all.extend(parsed.unclassified.into_iter().map(|item| GitlabReference {
        value: item.value,
        line: item.line,
        reason: Some(item.reason),
    }));
    all.sort_by_key(|item| item.line);
    all
}
