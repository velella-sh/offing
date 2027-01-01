//! Port of `src/detectors/github-actions-node.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::github_actions_matrix::{
    Document, InputScope, Node, NodeKind, ScalarValue, expand_matrix, follow, job_entries, map_get,
    parse_document, resolve_input,
};

pub use crate::port::detectors::github_actions_matrix::runtime_input_text;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupNodeVersion {
    pub value: String,
    pub line: usize,
    pub expression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combinations: Option<Vec<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupRuntime {
    Node,
    Python,
}

#[derive(Clone, Debug)]
pub struct SetupInput {
    pub component: String,
    pub key: String,
}

impl SetupRuntime {
    pub fn input(self) -> SetupInput {
        match self {
            SetupRuntime::Node => SetupInput {
                component: "actions/setup-node".into(),
                key: "node-version".into(),
            },
            SetupRuntime::Python => SetupInput {
                component: "actions/setup-python".into(),
                key: "python-version".into(),
            },
        }
    }
}

fn scalar_value(node: &Node, document: &Document) -> Option<String> {
    let node = follow(document, Some(node))?;
    match &node.kind {
        NodeKind::Scalar(scalar) => match &scalar.value {
            ScalarValue::String(text) => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn setup_runtime_input<'a>(
    document: &'a Document,
    step: &'a Node,
    input: &SetupInput,
) -> Option<Node> {
    if !step.is_map() {
        return None;
    }
    let uses = map_get(step, "uses")?;
    let uses = scalar_value(uses, document)?;
    let prefix = format!("{}@", input.component.to_lowercase());
    if !uses.to_lowercase().starts_with(&prefix) {
        return None;
    }
    let inputs = map_get(step, "with")?;
    if !inputs.is_map() {
        return None;
    }
    let version = map_get(inputs, &input.key)?;
    version.is_scalar().then_some(version.clone())
}

fn job_matrix(document: &Document, job: &Node) -> Option<Node> {
    let strategy = map_get(job, "strategy")?;
    let strategy = follow(document, Some(strategy))?;
    let matrix = map_get(&strategy, "matrix")?;
    let matrix = follow(document, Some(matrix))?;
    matrix.is_map().then_some(matrix)
}

fn has_anchors(document: &Document, node: &Node) -> bool {
    if !document.anchors.is_empty() {
        return true;
    }
    match &node.kind {
        NodeKind::Alias(_) => true,
        NodeKind::Map(entries) => entries
            .iter()
            .any(|entry| has_anchors(document, &entry.key) || has_anchors(document, &entry.value)),
        NodeKind::Seq(items) => items.iter().any(|item| has_anchors(document, item)),
        NodeKind::Scalar(_) => false,
    }
}

fn resolve_versions(contents: &str, input: &SetupInput) -> (Vec<SetupNodeVersion>, bool) {
    let Some(document) = parse_document(contents) else {
        return (Vec::new(), false);
    };
    if !document.contents.is_map() {
        return (Vec::new(), false);
    }
    let anchored = has_anchors(&document, &document.contents);
    let workflow_env = map_get(&document.contents, "env").cloned();
    let mut versions = Vec::new();
    for job in job_entries(&document.contents) {
        if !job.value.is_map() {
            continue;
        }
        let Some(steps) = map_get(&job.value, "steps") else {
            continue;
        };
        let Some(steps) = follow(&document, Some(steps)) else {
            continue;
        };
        let Some(items) = steps.seq_items() else {
            continue;
        };
        let matrix = job_matrix(&document, &job.value);
        let expanded = expand_matrix(&document, &job.value);
        let job_env = map_get(&job.value, "env").cloned();
        for step in items {
            let Some(version) = setup_runtime_input(&document, step, input) else {
                continue;
            };
            let step_env = map_get(step, "env").cloned();
            let scope = InputScope {
                document: &document,
                matrix: expanded.clone(),
                env: vec![step_env, job_env.clone(), workflow_env.clone()],
            };
            let _ = &matrix;
            for entry in resolve_input(&scope, &version) {
                versions.push(SetupNodeVersion {
                    value: entry.value,
                    line: entry.line,
                    expression: entry.expression,
                    combinations: entry.combinations,
                });
            }
        }
    }
    (versions, anchored)
}

pub fn setup_runtime_versions(contents: &str, runtime: SetupRuntime) -> Vec<SetupNodeVersion> {
    setup_versions(contents, &runtime.input())
}

pub fn setup_versions(contents: &str, input: &SetupInput) -> Vec<SetupNodeVersion> {
    resolve_versions(contents, input).0
}

pub fn setup_node_versions(contents: &str) -> Vec<SetupNodeVersion> {
    setup_runtime_versions(contents, SetupRuntime::Node)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum NodeVersionClass {
    Versions { lowest: String, highest: String },
    Unclassified { reason: String },
}

const UNBOUNDED: &str = "999999";

static LITERAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^v?(\d+)(?:\.(\d+|x|\*))?(?:\.(\d+|x|\*))?$").unwrap());

fn open(part: Option<&str>) -> bool {
    part.is_none_or(|value| matches!(value.to_ascii_lowercase().as_str(), "x" | "*"))
}

pub fn classify_node_version(value: &str) -> NodeVersionClass {
    let Some(captures) = LITERAL.captures(value) else {
        return NodeVersionClass::Unclassified {
            reason: format!("\"{value}\" is not a plain version, so Offing does not read it"),
        };
    };
    let major = captures.get(1).map(|m| m.as_str()).unwrap_or("");
    let minor = captures.get(2).map(|m| m.as_str());
    let patch = captures.get(3).map(|m| m.as_str());
    if open(minor) {
        return NodeVersionClass::Versions {
            lowest: format!("{major}.0.0"),
            highest: format!("{major}.{UNBOUNDED}.{UNBOUNDED}"),
        };
    }
    let minor_text = minor.unwrap_or("0");
    if open(patch) {
        return NodeVersionClass::Versions {
            lowest: format!("{major}.{minor_text}.0"),
            highest: format!("{major}.{minor_text}.{UNBOUNDED}"),
        };
    }
    let patch_text = patch.unwrap_or("0");
    NodeVersionClass::Versions {
        lowest: format!("{major}.{minor_text}.{patch_text}"),
        highest: format!("{major}.{minor_text}.{patch_text}"),
    }
}

#[allow(dead_code)]
fn _deleted(_: Value) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_node_versions() {
        assert_eq!(
            classify_node_version("20"),
            NodeVersionClass::Versions {
                lowest: "20.0.0".into(),
                highest: "20.999999.999999".into()
            }
        );
        assert!(matches!(
            classify_node_version("latest"),
            NodeVersionClass::Unclassified { .. }
        ));
    }
}
