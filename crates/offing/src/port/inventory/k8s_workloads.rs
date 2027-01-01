//! Port of `src/inventory/k8s-workloads.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::detectors::kubernetes::api_version::{is_kind, rule_version, split_api_version};

use super::types::{InventoryItem, StaticImporter};

pub const K8S_WORKLOADS_IMPORTER_ID: &str = "k8s-workloads";

const PURL_PREFIX: &str = "pkg:generic/kubernetes/";
const DOCKER_HUB: &str = "docker.io";
const CLUSTER_SCOPE: &str = "cluster";
const CONTAINER_FIELDS: [&str; 2] = ["containers", "initContainers"];

static PLAIN_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?(\d+)(?:\.(\d+))?(?:\.(\d+))?$").expect("tag regex"));

fn pod_spec_path(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "Pod" => Some(&["spec"]),
        "Deployment" | "StatefulSet" | "DaemonSet" | "ReplicaSet" | "Job" => {
            Some(&["spec", "template", "spec"])
        }
        "CronJob" => Some(&["spec", "jobTemplate", "spec", "template", "spec"]),
        _ => None,
    }
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

/// ```typescript
/// listItems(document: unknown): Record<string, unknown>[] | undefined
/// ```
pub fn list_items(document: &Value) -> Option<Vec<Value>> {
    if !document.is_object() || document.get("kind").and_then(Value::as_str) != Some("List") {
        return None;
    }
    let entries = document.get("items").and_then(Value::as_array)?;
    if entries.is_empty() {
        return None;
    }
    let mut items = Vec::new();
    for entry in entries {
        if !entry.is_object()
            || !entry.get("apiVersion").is_some_and(Value::is_string)
            || !entry.get("kind").is_some_and(Value::is_string)
            || !entry.get("metadata").is_some_and(Value::is_object)
        {
            return None;
        }
        if entry.get("kind").and_then(Value::as_str) == Some("Node") {
            return None;
        }
        items.push(entry.clone());
    }
    Some(items)
}

fn encode_segment(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
}

fn pointer_of(segments: &[String]) -> String {
    segments
        .iter()
        .map(|segment| format!("/{}", encode_segment(segment)))
        .collect()
}

/// ```typescript
/// pointer(segments: readonly (string | number)[]): string
/// ```
pub fn pointer(segments: &[Value]) -> String {
    let encoded: Vec<String> = segments
        .iter()
        .map(|segment| match segment {
            Value::String(text) => text.clone(),
            Value::Number(number) => {
                crate::port::required::js_number(number.as_f64().unwrap_or_default())
            }
            other => crate::port::required::js_string(Some(other)),
        })
        .collect();
    pointer_of(&encoded)
}

/// ```typescript
/// resourceOf(metadata: Record<string, unknown>, kind: string): string | undefined
/// ```
pub fn resource_of(metadata: &Value, kind: &str) -> Option<String> {
    let name = metadata
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())?;
    let namespace = metadata
        .get("namespace")
        .and_then(Value::as_str)
        .filter(|namespace| !namespace.is_empty())
        .unwrap_or(CLUSTER_SCOPE);
    Some(format!("{namespace}/{kind}/{name}"))
}

/// ```typescript
/// apiVersionItem(item: Record<string, unknown>, file: string, index: number, resource: string): InventoryItem | undefined
/// ```
pub fn api_version_item(
    item: &Value,
    file: &str,
    index: usize,
    resource: &str,
) -> Option<InventoryItem> {
    let kind = item.get("kind").and_then(Value::as_str)?;
    let api_version = item.get("apiVersion").and_then(Value::as_str)?;
    if !is_kind(kind).ok()? {
        return None;
    }
    let split = split_api_version(api_version).ok()??;
    let group = split.get("group").and_then(Value::as_str)?;
    if group.is_empty() {
        return None;
    }
    let version = split.get("version").and_then(Value::as_str)?;
    let version = rule_version(version).ok()??;
    Some(InventoryItem {
        importer: K8S_WORKLOADS_IMPORTER_ID.into(),
        file: file.to_owned(),
        pointer: pointer_of(&["items".into(), index.to_string(), "apiVersion".into()]),
        resource: resource.to_owned(),
        purl: format!("{PURL_PREFIX}{group}/{kind}"),
        version: Some(version),
    })
}

/// ```typescript
/// imageVersion(tag: string | undefined): string | undefined
/// ```
pub fn image_version(tag: Option<&str>) -> Option<String> {
    let tag = tag?;
    let captures = PLAIN_TAG.captures(tag)?;
    let number = |index: usize, default: &str| -> String {
        captures
            .get(index)
            .map(|capture| capture.as_str())
            .unwrap_or(default)
            .parse::<u64>()
            .map(|value| value.to_string())
            .unwrap_or_else(|_| default.to_owned())
    };
    Some(format!(
        "{}.{}.{}",
        number(1, "0"),
        number(2, "0"),
        number(3, "0")
    ))
}

/// ```typescript
/// dockerPurl(repository: string): string
/// ```
pub fn docker_purl(repository: &str) -> String {
    format!("pkg:docker/{repository}")
}

/// ```typescript
/// podSpec(item: Record<string, unknown>, path: readonly string[]): Record<string, unknown> | undefined
/// ```
pub fn pod_spec(item: &Value, path: &[&str]) -> Option<Value> {
    let mut value = item;
    for key in path {
        value = value.get(*key)?;
        if !value.is_object() {
            return None;
        }
    }
    value.is_object().then(|| value.clone())
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageReference {
    pub value: String,
    pub pointer: String,
}

/// ```typescript
/// imageReferences(spec: Record<string, unknown>, base: readonly (string | number)[]): ImageReference[]
/// ```
pub fn image_references(spec: &Value, base: &[String]) -> Vec<ImageReference> {
    let mut references = Vec::new();
    for field in CONTAINER_FIELDS {
        let Some(containers) = spec.get(field).and_then(Value::as_array) else {
            continue;
        };
        for (index, container) in containers.iter().enumerate() {
            if !container.is_object() {
                continue;
            }
            let Some(image) = container
                .get("image")
                .and_then(Value::as_str)
                .filter(|image| !image.is_empty())
            else {
                continue;
            };
            let mut segments = base.to_vec();
            segments.push(field.into());
            segments.push(index.to_string());
            segments.push("image".into());
            references.push(ImageReference {
                value: image.to_owned(),
                pointer: pointer_of(&segments),
            });
        }
    }
    references
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    list_items(document).is_some()
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let Some(list) = list_items(document) else {
        return Vec::new();
    };
    let mut output = Vec::new();
    for (index, item) in list.iter().enumerate() {
        let Some(kind) = item.get("kind").and_then(Value::as_str) else {
            continue;
        };
        let Some(metadata) = item.get("metadata") else {
            continue;
        };
        if !metadata.is_object() {
            continue;
        }
        let Some(resource) = resource_of(metadata, kind) else {
            continue;
        };
        if let Some(api) = api_version_item(item, file, index, &resource) {
            output.push(api);
        }
        let Some(path) = pod_spec_path(kind) else {
            continue;
        };
        let Some(spec) = pod_spec(item, path) else {
            continue;
        };
        let mut base = vec!["items".to_owned(), index.to_string()];
        base.extend(path.iter().map(|part| (*part).to_owned()));
        let mut seen = HashSet::new();
        for reference in image_references(&spec, &base) {
            if seen.contains(&reference.value) {
                continue;
            }
            let Some(image) = parse_image_reference(&reference.value).ok().flatten() else {
                continue;
            };
            if image.get("registry").and_then(Value::as_str) != Some(DOCKER_HUB) {
                continue;
            }
            seen.insert(reference.value.clone());
            let version = image_version(image.get("tag").and_then(Value::as_str));
            let repository = image
                .get("repository")
                .and_then(Value::as_str)
                .unwrap_or_default();
            output.push(InventoryItem {
                importer: K8S_WORKLOADS_IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: reference.pointer,
                resource: resource.clone(),
                purl: docker_purl(repository),
                version,
            });
        }
    }
    output
}

fn detect_import(document: &Value, _file: &str) -> bool {
    detect(document)
}

fn items_import(document: &Value, file: &str) -> Vec<InventoryItem> {
    items(document, file)
}

pub fn importer() -> StaticImporter {
    StaticImporter {
        id: K8S_WORKLOADS_IMPORTER_ID,
        registries: &["container", "kubernetes"],
        detect: detect_import,
        items: items_import,
    }
}
