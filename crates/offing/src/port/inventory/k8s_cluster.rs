//! Port of `src/inventory/k8s-cluster.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::port::required::js_trim;

use super::types::{InventoryItem, StaticImporter};

pub const K8S_CLUSTER_IMPORTER_ID: &str = "k8s-cluster";

const KUBERNETES: &str = "pkg:generic/kubernetes";

static RELEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?(\d+)\.(\d+)(?:\.(\d+))?(?:[-+].*)?$").expect("release"));
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:\d{1,3}\.){3}\d{1,3}$|^[0-9a-f]*:[0-9a-f:.]*$").expect("address")
});
static SUSP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"SUSE Linux Enterprise Server (\d+)(?: SP(\d+))?").expect("sles"));
static VERSION_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d+(?:\.\d+)*").expect("version token"));
static RUNTIME_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+(?:\.\d+)*$").expect("runtime version"));

const OS_IMAGES: [(&str, &str); 12] = [
    (r"^Red Hat Enterprise Linux", "rhel"),
    (r"^SUSE Linux Enterprise Server", "sles"),
    (r"^AlmaLinux", "almalinux"),
    (r"^Amazon Linux", "amzn"),
    (r"^Alpine Linux", "alpine"),
    (r"^Bottlerocket", "bottlerocket"),
    (r"^CentOS", "centos"),
    (r"^Container-Optimized OS", "cos"),
    (r"^Debian", "debian"),
    (r"^Flatcar", "flatcar"),
    (r"^Rocky Linux", "rocky"),
    (r"^Ubuntu", "ubuntu"),
];

fn os_image_pattern(index: usize) -> &'static Regex {
    static PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        OS_IMAGES
            .iter()
            .map(|(pattern, _)| Regex::new(pattern).expect("os image pattern"))
            .collect()
    });
    &PATTERNS[index]
}

fn runtime_scheme(name: &str) -> Option<&'static str> {
    match name {
        "containerd" => Some("containerd"),
        "docker" => Some("docker"),
        "cri-o" => Some("cri-o"),
        "cri-dockerd" => Some("cri-dockerd"),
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
/// releaseVersion(value: string): string | undefined
/// ```
pub fn release_version(value: &str) -> Option<String> {
    let trimmed = js_trim(value);
    let captures = RELEASE.captures(trimmed)?;
    let major = captures.get(1)?.as_str();
    let minor = captures.get(2)?.as_str();
    let patch = captures
        .get(3)
        .map(|capture| capture.as_str())
        .unwrap_or("0");
    Some(format!("{major}.{minor}.{patch}"))
}

/// ```typescript
/// osImageVersion(image: string): string | undefined
/// ```
pub fn os_image_version(image: &str) -> Option<String> {
    if let Some(captures) = SUSP.captures(image) {
        let major = captures
            .get(1)
            .map(|capture| capture.as_str())
            .unwrap_or("0");
        let sp = captures
            .get(2)
            .map(|capture| capture.as_str())
            .unwrap_or("0");
        return Some(format!("{major}.{sp}"));
    }
    VERSION_TOKEN
        .find(image)
        .map(|found| found.as_str().to_owned())
}

/// ```typescript
/// runtimeVersion(runtime: string): string | undefined
/// ```
pub fn runtime_version(runtime: &str) -> Option<String> {
    RUNTIME_VERSION
        .is_match(runtime)
        .then(|| runtime.to_owned())
}

/// ```typescript
/// versionExport(document: unknown): Record<string, unknown> | undefined
/// ```
pub fn version_export(document: &Value) -> Option<Value> {
    if !document.is_object() {
        return None;
    }
    let server = document.get("serverVersion")?;
    if !server.is_object() {
        return None;
    }
    let git_version = server.get("gitVersion").and_then(Value::as_str)?;
    if js_trim(git_version).is_empty() {
        return None;
    }
    Some(server.clone())
}

/// ```typescript
/// nodeList(document: unknown): Record<string, unknown>[] | undefined
/// ```
pub fn node_list(document: &Value) -> Option<Vec<Value>> {
    if !document.is_object() || document.get("kind").and_then(Value::as_str) != Some("List") {
        return None;
    }
    let entries = document.get("items").and_then(Value::as_array)?;
    if entries.is_empty() {
        return None;
    }
    let mut nodes = Vec::new();
    for entry in entries {
        let valid = entry.is_object()
            && entry.get("kind").and_then(Value::as_str) == Some("Node")
            && entry.get("metadata").is_some_and(Value::is_object)
            && entry
                .get("status")
                .and_then(|status| status.get("nodeInfo"))
                .is_some_and(Value::is_object);
        if !valid {
            return None;
        }
        nodes.push(entry.clone());
    }
    Some(nodes)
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
    let parts: Vec<String> = segments
        .iter()
        .map(|segment| match segment {
            Value::String(text) => text.clone(),
            Value::Number(number) => {
                crate::port::required::js_number(number.as_f64().unwrap_or_default())
            }
            other => crate::port::required::js_string(Some(other)),
        })
        .collect();
    pointer_of(&parts)
}

/// ```typescript
/// controlPlaneItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn control_plane_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let Some(server) = version_export(document) else {
        return Vec::new();
    };
    let Some(git_version) = server.get("gitVersion").and_then(Value::as_str) else {
        return Vec::new();
    };
    let Some(version) = release_version(git_version) else {
        return Vec::new();
    };
    vec![InventoryItem {
        importer: K8S_CLUSTER_IMPORTER_ID.into(),
        file: file.to_owned(),
        pointer: pointer_of(&["serverVersion".into(), "gitVersion".into()]),
        resource: "control-plane".into(),
        purl: KUBERNETES.into(),
        version: Some(version),
    }]
}

fn node_item(
    index: usize,
    field: &str,
    name: &str,
    file: &str,
    purl: &str,
    version: Option<String>,
) -> InventoryItem {
    InventoryItem {
        importer: K8S_CLUSTER_IMPORTER_ID.into(),
        file: file.to_owned(),
        pointer: pointer_of(&[
            "items".into(),
            index.to_string(),
            "status".into(),
            "nodeInfo".into(),
            field.into(),
        ]),
        resource: name.to_owned(),
        purl: purl.to_owned(),
        version,
    }
}

fn kubelet_item(node_info: &Value, name: &str, index: usize, file: &str) -> Option<InventoryItem> {
    let kubelet = node_info.get("kubeletVersion").and_then(Value::as_str)?;
    let version = release_version(kubelet)?;
    Some(node_item(
        index,
        "kubeletVersion",
        name,
        file,
        KUBERNETES,
        Some(version),
    ))
}

fn os_image_item(node_info: &Value, name: &str, index: usize, file: &str) -> Option<InventoryItem> {
    let image = node_info.get("osImage").and_then(Value::as_str)?;
    if js_trim(image).is_empty() {
        return None;
    }
    let (position, (_, distribution)) = OS_IMAGES
        .iter()
        .enumerate()
        .find(|(position, _)| os_image_pattern(*position).is_match(image))?;
    let _ = position;
    Some(node_item(
        index,
        "osImage",
        name,
        file,
        &format!("pkg:generic/{distribution}"),
        os_image_version(image),
    ))
}

fn runtime_item(node_info: &Value, name: &str, index: usize, file: &str) -> Option<InventoryItem> {
    let runtime = node_info
        .get("containerRuntimeVersion")
        .and_then(Value::as_str)?;
    let separator = runtime.find("://")?;
    let scheme = runtime_scheme(&runtime[..separator])?;
    Some(node_item(
        index,
        "containerRuntimeVersion",
        name,
        file,
        &format!("pkg:generic/{scheme}"),
        runtime_version(&runtime[separator + 3..]),
    ))
}

/// ```typescript
/// nodeInfoItems(nodeInfo: Record<string, unknown>, name: string, index: number, file: string): InventoryItem[]
/// ```
pub fn node_info_items(
    node_info: &Value,
    name: &str,
    index: usize,
    file: &str,
) -> Vec<InventoryItem> {
    [
        kubelet_item(node_info, name, index, file),
        os_image_item(node_info, name, index, file),
        runtime_item(node_info, name, index, file),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// ```typescript
/// nodeItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn node_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let Some(nodes) = node_list(document) else {
        return Vec::new();
    };
    let mut output = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        let Some(metadata) = node.get("metadata") else {
            continue;
        };
        let Some(node_info) = node.get("status").and_then(|status| status.get("nodeInfo")) else {
            continue;
        };
        if !metadata.is_object() || !node_info.is_object() {
            continue;
        }
        let Some(name) = metadata.get("name").and_then(Value::as_str) else {
            continue;
        };
        if name.is_empty() || ADDRESS.is_match(name) {
            continue;
        }
        output.extend(node_info_items(node_info, name, index, file));
    }
    output
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    version_export(document).is_some() || node_list(document).is_some()
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = control_plane_items(document, file);
    output.extend(node_items(document, file));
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
        id: K8S_CLUSTER_IMPORTER_ID,
        registries: &["kubernetes", "container"],
        detect: detect_import,
        items: items_import,
    }
}
