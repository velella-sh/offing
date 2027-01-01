//! Port of `src/detectors/ci-images/parse-circleci.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::Node;
use crate::port::detectors::kubernetes::index::yaml;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CircleciImageReference {
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CircleciUnclassifiedReference {
    pub value: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CircleciParseResult {
    pub declarations: Vec<CircleciImageReference>,
    pub unclassified: Vec<CircleciUnclassifiedReference>,
}

impl CircleciParseResult {
    pub fn empty() -> Self {
        Self {
            declarations: Vec::new(),
            unclassified: Vec::new(),
        }
    }
}

fn matches_current_image(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("cimg/") else {
        return false;
    };
    let Some(name) = rest.strip_suffix(":current") else {
        return false;
    };
    !name.is_empty() && !name.contains(':')
}

fn classify_exact(value: &str) -> Option<&'static str> {
    if value.contains('$') || value.contains("<<") {
        return Some("dynamic");
    }
    if value == "latest"
        || value.ends_with("-latest")
        || value.ends_with(":latest")
        || matches_current_image(value)
    {
        return Some("floating");
    }
    None
}

fn collect_image(
    node: Option<&Node>,
    declarations: &mut Vec<CircleciImageReference>,
    unclassified: &mut Vec<CircleciUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    let Some(scalar) = node.scalar() else {
        return;
    };
    let crate::port::detectors::github_actions_matrix::ScalarValue::String(value) = &scalar.value
    else {
        return;
    };
    if yaml::is_alias_scalar(node) {
        return;
    }
    if value.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
        return;
    }
    let line = node.line;
    if let Some(reason) = classify_exact(value) {
        unclassified.push(CircleciUnclassifiedReference {
            value: value.clone(),
            line,
            reason: reason.to_owned(),
        });
    } else {
        declarations.push(CircleciImageReference {
            value: value.clone(),
            line,
        });
    }
}

fn collect_docker(
    node: Option<&Node>,
    declarations: &mut Vec<CircleciImageReference>,
    unclassified: &mut Vec<CircleciUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    let Some(items) = node.seq_items() else {
        return;
    };
    for item in items {
        if !item.is_map() {
            continue;
        }
        collect_image(
            yaml::map_get_node(item, "image"),
            declarations,
            unclassified,
        );
    }
}

fn collect_machine(
    node: Option<&Node>,
    declarations: &mut Vec<CircleciImageReference>,
    unclassified: &mut Vec<CircleciUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    if !node.is_map() {
        return;
    }
    collect_image(
        yaml::map_get_node(node, "image"),
        declarations,
        unclassified,
    );
}

fn collect_executors(
    node: Option<&Node>,
    declarations: &mut Vec<CircleciImageReference>,
    unclassified: &mut Vec<CircleciUnclassifiedReference>,
) {
    let Some(node) = node else { return };
    let Some(entries) = node.map_entries() else {
        return;
    };
    for item in entries {
        if !item.value.is_map() {
            continue;
        }
        collect_docker(
            yaml::map_get_node(&item.value, "docker"),
            declarations,
            unclassified,
        );
        collect_machine(
            yaml::map_get_node(&item.value, "machine"),
            declarations,
            unclassified,
        );
    }
}

fn collect_orbs(node: Option<&Node>, unclassified: &mut Vec<CircleciUnclassifiedReference>) {
    let Some(node) = node else { return };
    let Some(entries) = node.map_entries() else {
        return;
    };
    for item in entries {
        let Some(scalar) = item.value.scalar() else {
            continue;
        };
        let crate::port::detectors::github_actions_matrix::ScalarValue::String(value) =
            &scalar.value
        else {
            continue;
        };
        if yaml::is_alias_scalar(&item.value) {
            continue;
        }
        if value.encode_utf16().count() <= MAXIMUM_LINE_LENGTH {
            unclassified.push(CircleciUnclassifiedReference {
                value: value.clone(),
                line: item.value.line,
                reason: "orb-not-resolved".to_owned(),
            });
        }
    }
}

/// Pure, bounded parser for local CircleCI executor images and orb references.
pub fn parse_circleci(contents: &str) -> CircleciParseResult {
    let mut result = CircleciParseResult::empty();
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
    collect_orbs(yaml::map_get_node(root, "orbs"), &mut result.unclassified);
    collect_executors(
        yaml::map_get_node(root, "jobs"),
        &mut result.declarations,
        &mut result.unclassified,
    );
    collect_executors(
        yaml::map_get_node(root, "executors"),
        &mut result.declarations,
        &mut result.unclassified,
    );
    result
}
