//! Port of `src/inventory/aws-eks.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::types::{InventoryItem, StaticImporter};

const IMPORTER_ID: &str = "aws-eks";
const EKS: &str = "pkg:generic/amazon-eks";
const AMAZON_LINUX: &str = "pkg:generic/amzn";

static RELEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+\.\d+(?:\.\d+)?$").expect("release"));

fn ami_type(value: &str) -> Option<&'static str> {
    Some(match value {
        "AL2_x86_64" | "AL2_x86_64_GPU" | "AL2_ARM_64" => "2",
        "AL2023_x86_64_STANDARD"
        | "AL2023_ARM_64_STANDARD"
        | "AL2023_x86_64_NEURON"
        | "AL2023_x86_64_NVIDIA"
        | "AL2023_ARM_64_NVIDIA" => "2023",
        _ => return None,
    })
}

/// ```typescript
/// isObject(value: unknown): value is JsonObject
/// ```
pub fn is_object(value: &Value) -> bool {
    value.is_object()
}

fn is_text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// ```typescript
/// wrapped(entry: JsonObject, key: string): JsonObject | undefined
/// ```
pub fn wrapped<'a>(entry: &'a Value, key: &str) -> Option<&'a Value> {
    entry.get(key).filter(|value| value.is_object())
}

/// ```typescript
/// releaseLine(value: unknown): string | undefined
/// ```
pub fn release_line(value: Option<&Value>) -> Option<String> {
    let text = is_text(value)?;
    RELEASE.is_match(text).then(|| text.to_owned())
}

/// ```typescript
/// isWrapper(entry: JsonObject): boolean
/// ```
pub fn is_wrapper(entry: &Value) -> bool {
    wrapped(entry, "cluster").is_some() || wrapped(entry, "nodegroup").is_some()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wrapper {
    pub entry: Value,
    pub prefix: String,
}

/// ```typescript
/// wrappers(document: unknown): Wrapper[]
/// ```
pub fn wrappers(document: &Value) -> Vec<Wrapper> {
    if document.is_object() {
        return if is_wrapper(document) {
            vec![Wrapper {
                entry: document.clone(),
                prefix: String::new(),
            }]
        } else {
            Vec::new()
        };
    }
    let Some(entries) = document.as_array() else {
        return Vec::new();
    };
    if entries.is_empty() {
        return Vec::new();
    }
    for entry in entries {
        if !entry.is_object() || !is_wrapper(entry) {
            return Vec::new();
        }
    }
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| Wrapper {
            entry: entry.clone(),
            prefix: format!("/{index}"),
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub pointer: String,
    pub resource: String,
    pub purl: String,
    pub version: String,
}

fn cluster_claims(cluster: Option<&Value>, prefix: &str) -> Vec<Claim> {
    let Some(cluster) = cluster else {
        return Vec::new();
    };
    let Some(resource) = is_text(cluster.get("name")) else {
        return Vec::new();
    };
    let Some(version) = release_line(cluster.get("version")) else {
        return Vec::new();
    };
    vec![Claim {
        pointer: format!("{prefix}/cluster/version"),
        resource: resource.to_owned(),
        purl: EKS.into(),
        version,
    }]
}

fn nodegroup_claims(nodegroup: Option<&Value>, prefix: &str) -> Vec<Claim> {
    let Some(nodegroup) = nodegroup else {
        return Vec::new();
    };
    let Some(name) = is_text(nodegroup.get("nodegroupName")) else {
        return Vec::new();
    };
    let resource = match is_text(nodegroup.get("clusterName")) {
        Some(cluster) => format!("{cluster}/{name}"),
        None => name.to_owned(),
    };
    let mut claims = Vec::new();
    if let Some(version) = release_line(nodegroup.get("version")) {
        claims.push(Claim {
            pointer: format!("{prefix}/nodegroup/version"),
            resource: resource.clone(),
            purl: EKS.into(),
            version,
        });
    }
    if let Some(ami) = is_text(nodegroup.get("amiType")).and_then(ami_type) {
        claims.push(Claim {
            pointer: format!("{prefix}/nodegroup/amiType"),
            resource,
            purl: AMAZON_LINUX.into(),
            version: ami.into(),
        });
    }
    claims
}

/// ```typescript
/// claims(document: unknown): Claim[]
/// ```
pub fn claims(document: &Value) -> Vec<Claim> {
    wrappers(document)
        .iter()
        .flat_map(|wrapper| {
            let mut found = cluster_claims(wrapped(&wrapper.entry, "cluster"), &wrapper.prefix);
            found.extend(nodegroup_claims(
                wrapped(&wrapper.entry, "nodegroup"),
                &wrapper.prefix,
            ));
            found
        })
        .collect()
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    !claims(document).is_empty()
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    claims(document)
        .into_iter()
        .map(|claim| InventoryItem {
            importer: IMPORTER_ID.into(),
            file: file.to_owned(),
            pointer: claim.pointer,
            resource: claim.resource,
            purl: claim.purl,
            version: Some(claim.version),
        })
        .collect()
}

fn detect_import(document: &Value, _file: &str) -> bool {
    detect(document)
}

fn items_import(document: &Value, file: &str) -> Vec<InventoryItem> {
    items(document, file)
}

pub fn importer() -> StaticImporter {
    StaticImporter {
        id: IMPORTER_ID,
        registries: &["container", "kubernetes"],
        detect: detect_import,
        items: items_import,
    }
}
