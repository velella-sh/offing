//! Port of `src/detectors/shell/parse-workflow.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::container::parse_image::{is_interpolated, parse_image_reference};
use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowDeclaration {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug)]
struct Literal {
    value: String,
    line: usize,
}

fn read_literal(node: Option<&Node>) -> Option<Literal> {
    let node = node?;
    let scalar = node.scalar()?;
    let ScalarValue::String(raw) = &scalar.value else {
        return None;
    };
    if raw.starts_with(yaml::ALIAS_MARKER) {
        return None;
    }
    let value = js_trim(raw);
    if value.is_empty() || value.contains("${{") {
        return None;
    }
    Some(Literal {
        value: value.to_owned(),
        line: node.line,
    })
}

fn read_shell(defaults: Option<&Node>, out: &mut Vec<WorkflowDeclaration>) {
    let Some(defaults) = defaults else { return };
    if !defaults.is_map() {
        return;
    }
    let Some(run) = yaml::map_get_node(defaults, "run") else {
        return;
    };
    if !run.is_map() {
        return;
    }
    push_shell(yaml::map_get_node(run, "shell"), out);
}

fn push_shell(node: Option<&Node>, out: &mut Vec<WorkflowDeclaration>) {
    if let Some(found) = read_literal(node) {
        out.push(WorkflowDeclaration {
            kind: "shell".to_owned(),
            product: None,
            value: found.value,
            line: found.line,
        });
    }
}

fn read_image(node: Option<&Node>, out: &mut Vec<WorkflowDeclaration>) {
    let Some(found) = read_literal(node) else {
        return;
    };
    if is_interpolated(&found.value).unwrap_or(true) {
        return;
    }
    let Ok(Some(reference)) = parse_image_reference(&found.value) else {
        return;
    };
    let Some(tag) = reference.get("tag").and_then(|value| value.as_str()) else {
        return;
    };
    let registry = reference
        .get("registry")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    let repository = reference
        .get("repository")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    let Some(product) = pinned_image_product(registry, repository) else {
        return;
    };
    out.push(WorkflowDeclaration {
        kind: "image".to_owned(),
        product: Some(product.to_owned()),
        value: tag.to_owned(),
        line: found.line,
    });
}

fn pinned_image_product(registry: &str, repository: &str) -> Option<&'static str> {
    if registry == "mcr.microsoft.com" && repository == "powershell" {
        return Some("powershell");
    }
    if registry == "docker.io" && repository == "library/bash" {
        return Some("bash");
    }
    None
}

fn read_job(job: Option<&Node>, out: &mut Vec<WorkflowDeclaration>) {
    let Some(job) = job else { return };
    if !job.is_map() {
        return;
    }
    read_shell(yaml::map_get_node(job, "defaults"), out);
    let container = yaml::map_get_node(job, "container");
    let image = container.and_then(|node| {
        if node.is_map() {
            yaml::map_get_node(node, "image")
        } else {
            Some(node)
        }
    });
    read_image(image, out);
    if let Some(services) = yaml::map_get_node(job, "services")
        && let Some(entries) = services.map_entries()
    {
        for service in entries {
            if service.value.is_map() {
                read_image(yaml::map_get_node(&service.value, "image"), out);
            }
        }
    }
    read_steps(yaml::map_get_node(job, "steps"), out);
}

fn read_steps(steps: Option<&Node>, out: &mut Vec<WorkflowDeclaration>) {
    let Some(steps) = steps else { return };
    let Some(items) = steps.seq_items() else {
        return;
    };
    for step in items {
        if step.is_map() {
            push_shell(yaml::map_get_node(step, "shell"), out);
        }
    }
}

/// Parse shell and image declarations from a workflow file.
pub fn parse_workflow(contents: &str) -> Vec<WorkflowDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() || yaml::has_alias(&document.contents) {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    read_shell(
        yaml::map_get_node(&document.contents, "defaults"),
        &mut declarations,
    );
    if let Some(jobs) = yaml::map_get_node(&document.contents, "jobs")
        && let Some(entries) = jobs.map_entries()
    {
        for job in entries {
            read_job(Some(&job.value), &mut declarations);
        }
    }
    declarations.sort_by_key(|declaration| declaration.line);
    declarations
}
