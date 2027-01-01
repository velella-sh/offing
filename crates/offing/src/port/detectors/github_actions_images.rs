//! Port of `src/detectors/github-actions-images.ts`.

use serde_json::Value;

use crate::port::detectors::container::image_lifecycle::{
    ImageRules, image_lifecycle, image_reference, lifecycle_matches, rules_for,
};
use crate::port::detectors::github_actions_matrix::{
    InputScope, Node, NodeKind, ResolvedInput, ScalarValue, expand_matrix, follow, job_entries,
    map_get, matrix_note, parse_document, resolve_input,
};
use crate::port::required::CoreResult;
use crate::port::rule_finding::rule_finding;
use crate::types::{DetectorFinding, DetectorUnclassifiedReference, SourceLocation};

const DOCKER_USES: &str = "docker://";

fn scalar_string(node: &Node) -> Option<&str> {
    match &node.kind {
        NodeKind::Scalar(scalar) => match &scalar.value {
            ScalarValue::String(text) => Some(text),
            _ => None,
        },
        _ => None,
    }
}

fn step_images(
    document: &crate::port::detectors::github_actions_matrix::Document,
    job: &Node,
) -> Vec<ResolvedInput> {
    let Some(steps) = map_get(job, "steps") else {
        return Vec::new();
    };
    let Some(steps) = follow(document, Some(steps)) else {
        return Vec::new();
    };
    let Some(items) = steps.seq_items() else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for step in items {
        let Some(step) = follow(document, Some(step)) else {
            continue;
        };
        if !step.is_map() {
            continue;
        }
        let Some(node) = map_get(&step, "uses") else {
            continue;
        };
        let Some(node) = follow(document, Some(node)) else {
            continue;
        };
        let Some(value) = scalar_string(&node) else {
            continue;
        };
        let Some(rest) = value.strip_prefix(DOCKER_USES) else {
            continue;
        };
        result.push(ResolvedInput {
            value: rest.to_owned(),
            line: node.line,
            expression: false,
            combinations: None,
        });
    }
    result
}

fn image_node(
    document: &crate::port::detectors::github_actions_matrix::Document,
    value: Option<&Node>,
) -> Option<Node> {
    let value = follow(document, value)?;
    if value.is_map() {
        let image = map_get(&value, "image")?;
        follow(document, Some(image))
    } else {
        Some(value)
    }
}

fn job_image_nodes(
    document: &crate::port::detectors::github_actions_matrix::Document,
    job: &Node,
) -> Vec<Node> {
    let mut result = Vec::new();
    if let Some(container) = image_node(document, map_get(job, "container")) {
        result.push(container);
    }
    if let Some(services) = map_get(job, "services")
        && let Some(services) = follow(document, Some(services))
    {
        for entry in services.map_entries().unwrap_or(&[]) {
            if let Some(node) = image_node(document, Some(&entry.value)) {
                result.push(node);
            }
        }
    }
    result
}

fn declared_images(contents: &str) -> Vec<ResolvedInput> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let mut result = Vec::new();
    for job in job_entries(&document.contents) {
        if !job.value.is_map() {
            continue;
        }
        let scope = InputScope {
            document: &document,
            matrix: expand_matrix(&document, &job.value),
            env: Vec::new(),
        };
        for node in job_image_nodes(&document, &job.value) {
            if scalar_string(&node).is_some() {
                result.extend(resolve_input(&scope, &node));
            }
        }
        result.extend(step_images(&document, &job.value));
    }
    result
}

/// Judges one literal image with the container image rules. A dynamic or invalid value is skipped.
pub fn judge_image(
    value: &str,
    line: usize,
    path: &str,
    rules: &ImageRules,
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
    note: &str,
) -> CoreResult<()> {
    let Some(image) = image_reference(value) else {
        return Ok(());
    };
    let lifecycle = image_lifecycle(&image, rules)?;
    for entry in lifecycle_matches(&lifecycle) {
        let summary = format!(
            "{path} uses {value}{note}. {}",
            entry
                .rule
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or("")
        );
        findings.push(rule_finding(&entry.rule, path, line as f64, &summary)?);
    }
    if let Some(reason) = &lifecycle.reason
        && rules_for(&image, rules).is_some()
    {
        unclassified.push(DetectorUnclassifiedReference {
            component: image.repository.clone(),
            reference: value.to_owned(),
            reason: format!("{reason}{note}"),
            location: SourceLocation {
                path: path.to_owned(),
                line: Some(line as f64),
                column: None,
                json_pointer: None,
            },
        });
    }
    Ok(())
}

/// Judges the `container:`, `services:` and `uses: docker://` images of a workflow's jobs.
pub fn judge_job_images(
    contents: &str,
    path: &str,
    rules: &ImageRules,
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    for entry in declared_images(contents) {
        if entry.expression {
            unclassified.push(DetectorUnclassifiedReference {
                component: "container image".to_owned(),
                reference: entry.value,
                reason: format!(
                    "the image is an expression, which Offing does not evaluate{}",
                    matrix_note(entry.combinations.as_deref())
                ),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(entry.line as f64),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        }
        judge_image(
            &entry.value,
            entry.line,
            path,
            rules,
            findings,
            unclassified,
            &matrix_note(entry.combinations.as_deref()),
        )?;
    }
    Ok(())
}
