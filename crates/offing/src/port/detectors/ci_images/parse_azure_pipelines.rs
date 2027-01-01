//! Port of `src/detectors/ci-images/parse-azure-pipelines.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::ci_images::reference::utf16_len;
use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::kubernetes::index::yaml;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AzureImageReference {
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AzureUnclassifiedReference {
    pub value: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AzurePipelinesParseResult {
    pub declarations: Vec<AzureImageReference>,
    pub unclassified: Vec<AzureUnclassifiedReference>,
}

impl AzurePipelinesParseResult {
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

fn classify(value: &str) -> Option<&'static str> {
    if value.contains('$') {
        return Some("dynamic");
    }
    if value == "latest" || value.ends_with("-latest") {
        return Some("floating");
    }
    None
}

fn collect_image(
    node: Option<&Node>,
    declarations: &mut Vec<AzureImageReference>,
    unclassified: &mut Vec<AzureUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    let Some(value) = scalar_string(node) else {
        return;
    };
    if utf16_len(value) > MAXIMUM_LINE_LENGTH {
        return;
    }
    let line = node.line;
    if let Some(reason) = classify(value) {
        unclassified.push(AzureUnclassifiedReference {
            value: value.to_owned(),
            line,
            reason: reason.to_owned(),
        });
    } else {
        declarations.push(AzureImageReference {
            value: value.to_owned(),
            line,
        });
    }
}

fn collect_pool(
    node: Option<&Node>,
    declarations: &mut Vec<AzureImageReference>,
    unclassified: &mut Vec<AzureUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    if !node.is_map() {
        return;
    }
    collect_image(
        yaml::map_get_node(node, "vmImage"),
        declarations,
        unclassified,
    );
}

fn collect_jobs(
    node: Option<&Node>,
    declarations: &mut Vec<AzureImageReference>,
    unclassified: &mut Vec<AzureUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    let Some(items) = node.seq_items() else {
        return;
    };
    for job in items {
        if !job.is_map() {
            continue;
        }
        collect_pool(yaml::map_get_node(job, "pool"), declarations, unclassified);
    }
}

/// Pure, bounded parser for Azure Pipelines `pool.vmImage`.
pub fn parse_azure_pipelines(contents: &str) -> AzurePipelinesParseResult {
    let mut result = AzurePipelinesParseResult::empty();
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
    collect_pool(
        yaml::map_get_node(root, "pool"),
        &mut result.declarations,
        &mut result.unclassified,
    );
    collect_jobs(
        yaml::map_get_node(root, "jobs"),
        &mut result.declarations,
        &mut result.unclassified,
    );
    if let Some(stages) = yaml::map_get_node(root, "stages")
        && let Some(stage_items) = stages.seq_items()
    {
        for stage in stage_items {
            if !stage.is_map() {
                continue;
            }
            collect_pool(
                yaml::map_get_node(stage, "pool"),
                &mut result.declarations,
                &mut result.unclassified,
            );
            collect_jobs(
                yaml::map_get_node(stage, "jobs"),
                &mut result.declarations,
                &mut result.unclassified,
            );
        }
    }
    result
}
