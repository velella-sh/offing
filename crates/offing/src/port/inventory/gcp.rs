//! Port of `src/inventory/gcp.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::types::{InventoryItem, StaticImporter};

const IMPORTER_ID: &str = "gcp";
const FUNCTIONS_RUNTIME: &str = "pkg:generic/google-cloud-functions-runtime/";
const APPENGINE_RUNTIME: &str = "pkg:generic/google-appengine-runtime/";
const GKE: &str = "pkg:generic/google-gke";
const DOCKER_HUB: &str = "pkg:docker/library/";

static FUNCTIONS_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^projects/[^/]+/locations/[^/]+/functions/[^/]+$").expect("functions")
});
static APPENGINE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^apps/[^/]+/services/[^/]+/versions/[^/]+$").expect("appengine"));
static RUNTIME_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9._-]*$").expect("runtime"));
static IMAGE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9._-]*$").expect("image name"));
static IMAGE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d[0-9A-Za-z._-]*$").expect("image tag"));

/// ```typescript
/// isObject(value: unknown): value is JsonObject
/// ```
pub fn is_object(value: &Value) -> bool {
    value.is_object()
}

/// ```typescript
/// string(value: unknown): string | undefined
/// ```
pub fn string(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// ```typescript
/// resourceList(document: unknown): JsonObject[] | undefined
/// ```
pub fn resource_list(document: &Value) -> Option<Vec<Value>> {
    let entries = document.as_array()?;
    if entries.is_empty() || !entries.iter().all(Value::is_object) {
        return None;
    }
    Some(entries.clone())
}

/// ```typescript
/// shortName(path: string): string
/// ```
pub fn short_name(path: &str) -> String {
    path.split('/')
        .rev()
        .find(|segment| !segment.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| path.to_owned())
}

/// ```typescript
/// buildConfigRuntime(entry: JsonObject): string | undefined
/// ```
pub fn build_config_runtime(entry: &Value) -> Option<String> {
    entry
        .get("buildConfig")
        .filter(|config| config.is_object())
        .and_then(|config| string(config.get("runtime")))
}

/// ```typescript
/// containersOf(entry: JsonObject): JsonObject[] | undefined
/// ```
pub fn containers_of(entry: &Value) -> Option<Vec<Value>> {
    let metadata = entry.get("metadata")?;
    let spec = entry.get("spec")?;
    if !metadata.is_object() || text(metadata, "name").is_none() || !spec.is_object() {
        return None;
    }
    if !spec.get("template").is_some_and(Value::is_object) {
        return None;
    }
    let containers = spec.get("template")?.get("spec")?.get("containers")?;
    let containers = containers.as_array()?;
    Some(
        containers
            .iter()
            .filter(|item| item.is_object())
            .cloned()
            .collect(),
    )
}

/// ```typescript
/// isFunctions(document: unknown): boolean
/// ```
pub fn is_functions(document: &Value) -> bool {
    let Some(entries) = resource_list(document) else {
        return false;
    };
    entries.iter().any(|entry| {
        text(entry, "name").is_some_and(|name| FUNCTIONS_NAME.is_match(name))
            && (text(entry, "runtime").is_some() || build_config_runtime(entry).is_some())
    })
}

/// ```typescript
/// isAppEngine(document: unknown): boolean
/// ```
pub fn is_app_engine(document: &Value) -> bool {
    let Some(entries) = resource_list(document) else {
        return false;
    };
    entries.iter().any(|entry| {
        text(entry, "name").is_some_and(|name| APPENGINE_NAME.is_match(name))
            && text(entry, "runtime").is_some()
    })
}

/// ```typescript
/// isGke(document: unknown): boolean
/// ```
pub fn is_gke(document: &Value) -> bool {
    let Some(entries) = resource_list(document) else {
        return false;
    };
    entries.iter().any(|entry| {
        text(entry, "currentMasterVersion").is_some() || text(entry, "currentNodeVersion").is_some()
    })
}

/// ```typescript
/// isCloudRun(document: unknown): boolean
/// ```
pub fn is_cloud_run(document: &Value) -> bool {
    let Some(entries) = resource_list(document) else {
        return false;
    };
    entries.iter().any(|entry| {
        (text(entry, "kind") == Some("Service")
            || text(entry, "apiVersion") == Some("serving.knative.dev/v1"))
            && containers_of(entry).is_some()
    })
}

fn functions_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for (index, entry) in resource_list(document)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let Some(name) = text(entry, "name") else {
            continue;
        };
        let runtime = text(entry, "runtime")
            .map(str::to_owned)
            .or_else(|| build_config_runtime(entry));
        let Some(runtime) = runtime.filter(|runtime| RUNTIME_ID.is_match(runtime)) else {
            continue;
        };
        let pointer = if text(entry, "runtime").is_none() {
            format!("/{index}/buildConfig/runtime")
        } else {
            format!("/{index}/runtime")
        };
        output.push(InventoryItem {
            importer: IMPORTER_ID.into(),
            file: file.to_owned(),
            pointer,
            resource: short_name(name),
            purl: format!("{FUNCTIONS_RUNTIME}{runtime}"),
            version: None,
        });
    }
    output
}

fn app_engine_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for (index, entry) in resource_list(document)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let Some(name) = text(entry, "name") else {
            continue;
        };
        let Some(runtime) = text(entry, "runtime").filter(|runtime| RUNTIME_ID.is_match(runtime))
        else {
            continue;
        };
        output.push(InventoryItem {
            importer: IMPORTER_ID.into(),
            file: file.to_owned(),
            pointer: format!("/{index}/runtime"),
            resource: short_name(name),
            purl: format!("{APPENGINE_RUNTIME}{runtime}"),
            version: None,
        });
    }
    output
}

/// ```typescript
/// isComparableVersion(version: string): boolean
/// ```
pub fn is_comparable_version(version: &str) -> bool {
    velella_ebb::vers::version_scheme("semver")
        .and_then(|scheme| (scheme.compare)(version, version))
        .is_ok()
}

fn gke_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for (index, entry) in resource_list(document)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let Some(name) = text(entry, "name") else {
            continue;
        };
        let resource = short_name(name);
        let mut versions = HashSet::new();
        for field in ["currentMasterVersion", "currentNodeVersion"] {
            let Some(version) = text(entry, field) else {
                continue;
            };
            if versions.contains(version) || !is_comparable_version(version) {
                continue;
            }
            versions.insert(version.to_owned());
            output.push(InventoryItem {
                importer: IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: format!("/{index}/{field}"),
                resource: resource.clone(),
                purl: GKE.into(),
                version: Some(version.to_owned()),
            });
        }
    }
    output
}

/// ```typescript
/// publicBaseImage(reference: string): { name: string; version: string } | undefined
/// ```
pub fn public_base_image(reference: &str) -> Option<(String, String)> {
    let digest = reference.find('@');
    let mut path = match digest {
        Some(index) => &reference[..index],
        None => reference,
    };
    if path.contains('/') {
        if !path.starts_with("library/") || path["library/".len()..].contains('/') {
            return None;
        }
        path = &path["library/".len()..];
    }
    let colon = path.rfind(':')?;
    let name = &path[..colon];
    let version = &path[colon + 1..];
    if !IMAGE_NAME.is_match(name) || !IMAGE_TAG.is_match(version) || !is_comparable_version(version)
    {
        return None;
    }
    Some((name.to_owned(), version.to_owned()))
}

fn cloud_run_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for (index, entry) in resource_list(document)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let Some(containers) = containers_of(entry) else {
            continue;
        };
        let Some(metadata) = entry.get("metadata") else {
            continue;
        };
        let Some(resource) = string(metadata.get("name")) else {
            continue;
        };
        for (container_index, container) in containers.iter().enumerate() {
            let Some(image) = string(container.get("image")) else {
                continue;
            };
            let Some((name, version)) = public_base_image(&image) else {
                continue;
            };
            output.push(InventoryItem {
                importer: IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: format!("/{index}/spec/template/spec/containers/{container_index}/image"),
                resource: resource.clone(),
                purl: format!("{DOCKER_HUB}{name}"),
                version: Some(version),
            });
        }
    }
    output
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    is_gke(document) || is_functions(document) || is_app_engine(document) || is_cloud_run(document)
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    if is_gke(document) {
        gke_items(document, file)
    } else if is_functions(document) {
        functions_items(document, file)
    } else if is_app_engine(document) {
        app_engine_items(document, file)
    } else if is_cloud_run(document) {
        cloud_run_items(document, file)
    } else {
        Vec::new()
    }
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
        registries: &["container", "kubernetes", "serverless"],
        detect: detect_import,
        items: items_import,
    }
}
