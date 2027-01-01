//! Port of `src/inventory/azure.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::types::{InventoryItem, StaticImporter};

const IMPORTER_ID: &str = "azure";
const APP_SERVICE: &str = "pkg:generic/azure-app-service/";
const FUNCTIONS_RUNTIME: &str = "pkg:generic/azure-functions";
const AKS: &str = "pkg:generic/azure-aks";
const EXTENSION_VERSION: &str = "FUNCTIONS_EXTENSION_VERSION";
const STACK_FIELDS: [&str; 2] = ["linuxFxVersion", "windowsFxVersion"];

static STACK_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+(?:\.\d+)*)(?:-[0-9A-Za-z.]+)?$").expect("stack"));
static RUNTIME_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^~?(\d{1,2}(?:\.\d+){0,2})$").expect("runtime"));

fn stack_name(prefix: &str) -> Option<&'static str> {
    Some(match prefix {
        "DOTNETCORE" => "dotnet",
        "DOTNET-ISOLATED" => "dotnet-isolated",
        "JAVA" => "java",
        "NODE" => "node",
        "PHP" => "php",
        "PYTHON" => "python",
        _ => return None,
    })
}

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
/// siteConfigOf(entry: JsonObject): JsonObject | undefined
/// ```
pub fn site_config_of(entry: &Value) -> Option<Value> {
    entry
        .get("siteConfig")
        .filter(|config| config.is_object())
        .cloned()
}

/// ```typescript
/// isComparableVersion(version: string): boolean
/// ```
pub fn is_comparable_version(version: &str) -> bool {
    velella_ebb::vers::version_scheme("semver")
        .and_then(|scheme| (scheme.compare)(version, version))
        .is_ok()
}

/// ```typescript
/// stackReference(config: JsonObject): { field: string; value: string } | undefined
/// ```
pub fn stack_reference(config: &Value) -> Option<(String, String)> {
    for field in STACK_FIELDS {
        if let Some(value) = text(config, field) {
            return Some((field.to_owned(), value.to_owned()));
        }
    }
    None
}

/// ```typescript
/// declaredStack(config: JsonObject): { field: string; stack: string; version: string } | undefined
/// ```
pub fn declared_stack(config: &Value) -> Option<(String, String, String)> {
    let (field, value) = stack_reference(config)?;
    let parts: Vec<&str> = value.split('|').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let stack = stack_name(&parts[0].to_uppercase())?;
    let captures = STACK_VERSION.captures(parts[1])?;
    let version = captures.get(1)?.as_str();
    if !is_comparable_version(version) {
        return None;
    }
    Some((field, stack.to_owned(), version.to_owned()))
}

/// ```typescript
/// runtimeVersion(config: JsonObject): string | undefined
/// ```
pub fn runtime_version(config: &Value) -> Option<String> {
    let value = text(config, EXTENSION_VERSION)?;
    let captures = RUNTIME_VERSION.captures(value)?;
    Some(captures.get(1)?.as_str().to_owned())
}

fn is_function_app(kind: &str) -> bool {
    kind.split(',').any(|part| part == "functionapp")
}

/// ```typescript
/// isAppServiceSite(document: unknown): boolean
/// ```
pub fn is_app_service_site(document: &Value) -> bool {
    let Some(entries) = resource_list(document) else {
        return false;
    };
    entries.iter().any(|entry| {
        let Some(config) = site_config_of(entry) else {
            return false;
        };
        text(entry, "kind").is_some()
            && (stack_reference(&config).is_some() || runtime_version(&config).is_some())
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct AksVersion {
    pub pointer_suffix: String,
    pub version: Option<String>,
}

/// ```typescript
/// aksVersions(entry: JsonObject): { pointerSuffix: string; version: string | undefined }[]
/// ```
pub fn aks_versions(entry: &Value) -> Vec<AksVersion> {
    let mut versions = vec![AksVersion {
        pointer_suffix: "kubernetesVersion".into(),
        version: string(entry.get("kubernetesVersion")),
    }];
    let pools: Vec<&Value> = entry
        .get("agentPoolProfiles")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter(|pool| pool.is_object()).collect())
        .unwrap_or_default();
    for (index, pool) in pools.iter().enumerate() {
        versions.push(AksVersion {
            pointer_suffix: format!("agentPoolProfiles/{index}/orchestratorVersion"),
            version: string(pool.get("orchestratorVersion")),
        });
    }
    versions
}

/// ```typescript
/// isAks(document: unknown): boolean
/// ```
pub fn is_aks(document: &Value) -> bool {
    let Some(entries) = resource_list(document) else {
        return false;
    };
    entries.iter().any(|entry| {
        text(entry, "name").is_some()
            && aks_versions(entry)
                .iter()
                .any(|field| field.version.is_some())
    })
}

fn site_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for (index, entry) in resource_list(document)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let resource = string(entry.get("name"));
        let kind = string(entry.get("kind"));
        let config = site_config_of(entry);
        let (Some(resource), Some(kind), Some(config)) = (resource, kind, config) else {
            continue;
        };
        if let Some((field, stack, version)) = declared_stack(&config) {
            output.push(InventoryItem {
                importer: IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: format!("/{index}/siteConfig/{field}"),
                resource: resource.clone(),
                purl: format!("{APP_SERVICE}{stack}"),
                version: Some(version),
            });
        }
        if is_function_app(&kind)
            && let Some(version) = runtime_version(&config)
            && is_comparable_version(&version)
        {
            output.push(InventoryItem {
                importer: IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: format!("/{index}/siteConfig/{EXTENSION_VERSION}"),
                resource,
                purl: FUNCTIONS_RUNTIME.into(),
                version: Some(version),
            });
        }
    }
    output
}

fn aks_items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for (index, entry) in resource_list(document)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let Some(resource) = string(entry.get("name")) else {
            continue;
        };
        let mut seen = HashSet::new();
        for field in aks_versions(entry) {
            let Some(version) = field.version else {
                continue;
            };
            if seen.contains(&version) || !is_comparable_version(&version) {
                continue;
            }
            seen.insert(version.clone());
            output.push(InventoryItem {
                importer: IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: format!("/{index}/{}", field.pointer_suffix),
                resource: resource.clone(),
                purl: AKS.into(),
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
    is_app_service_site(document) || is_aks(document)
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    if is_aks(document) {
        return aks_items(document, file);
    }
    if is_app_service_site(document) {
        return site_items(document, file);
    }
    Vec::new()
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
        registries: &["serverless", "kubernetes"],
        detect: detect_import,
        items: items_import,
    }
}
