//! Port of `src/inventory/terraform-state.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::port::required::{js_number, js_string};

use super::types::{InventoryItem, StaticImporter};

const IMPORTER_ID: &str = "terraform-state";
const AWS_LAMBDA_RUNTIME: &str = "pkg:generic/aws-lambda-runtime/";
const GOOGLE_FUNCTIONS_RUNTIME: &str = "pkg:generic/google-cloud-functions-runtime/";
const AZURE_APP_SERVICE: &str = "pkg:generic/azure-app-service/";
const AMAZON_EKS: &str = "pkg:generic/amazon-eks";
const GOOGLE_GKE: &str = "pkg:generic/google-gke";
const AZURE_AKS: &str = "pkg:generic/azure-aks";

static RUNTIME_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*$").expect("runtime id"));
static GCP_RUNTIME_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9._-]*$").expect("gcp runtime id"));
static RELEASE_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d+(?:\.\d+){0,2}(?:[-+][0-9A-Za-z.-]+(?:\+[0-9A-Za-z.-]+)*)?$")
        .expect("release version")
});
static STACK_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+(?:\.\d+){0,2}$").expect("stack version"));

const AZURE_STACKS: [(&str, &str); 6] = [
    ("dotnet_version", "dotnet"),
    ("dotnet_isolated_version", "dotnet-isolated"),
    ("java_version", "java"),
    ("node_version", "node"),
    ("python_version", "python"),
    ("powershell_core_version", "powershell"),
];

fn engine_target(engine: &str) -> Option<(&'static str, Option<&'static str>)> {
    Some(match engine {
        "postgres" => (
            "pkg:generic/aws-rds/postgres",
            Some("pkg:generic/postgresql"),
        ),
        "mysql" => ("pkg:generic/aws-rds/mysql", Some("pkg:generic/mysql")),
        "aurora-postgresql" => (
            "pkg:generic/aws-aurora/postgresql",
            Some("pkg:generic/postgresql"),
        ),
        "aurora-mysql" | "aurora" => ("pkg:generic/aws-aurora/mysql", None),
        "redis" => (
            "pkg:generic/aws-elasticache/redis",
            Some("pkg:generic/redis"),
        ),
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
/// addressSuffix(address: string, type: string, name: string): string
/// ```
pub fn address_suffix(address: &str, resource_type: &str, name: &str) -> String {
    let marker = format!("{resource_type}.{name}");
    match address.rfind(&marker) {
        Some(start) => address[start + marker.len()..].to_owned(),
        None => String::new(),
    }
}

/// ```typescript
/// rawIndexSuffix(indexKey: unknown): string
/// ```
pub fn raw_index_suffix(index_key: Option<&Value>) -> String {
    match index_key {
        Some(Value::Number(number)) => {
            format!("[{}]", js_number(number.as_f64().unwrap_or_default()))
        }
        Some(Value::String(text)) if !text.is_empty() => {
            format!("[{}]", serde_json::to_string(text).unwrap_or_default())
        }
        _ => String::new(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StateInstance {
    pub resource_type: String,
    pub name: String,
    pub resource: String,
    pub values: Value,
    pub pointer: String,
}

fn module_instances(module: &Value, base: &str, instances: &mut Vec<StateInstance>) {
    if let Some(resources) = module.get("resources").and_then(Value::as_array) {
        for (index, entry) in resources.iter().enumerate() {
            if !entry.is_object() {
                continue;
            }
            let resource_type = is_text(entry.get("type"));
            let name = is_text(entry.get("name"));
            let values = entry.get("values").filter(|values| values.is_object());
            let (Some(resource_type), Some(name), Some(values)) = (resource_type, name, values)
            else {
                continue;
            };
            if entry.get("mode").and_then(Value::as_str) == Some("data") {
                continue;
            }
            let address = is_text(entry.get("address")).unwrap_or("");
            instances.push(StateInstance {
                resource_type: resource_type.to_owned(),
                name: name.to_owned(),
                resource: format!(
                    "{resource_type}.{name}{}",
                    address_suffix(address, resource_type, name)
                ),
                values: values.clone(),
                pointer: format!("{base}/resources/{index}/values"),
            });
        }
    }
    if let Some(children) = module.get("child_modules").and_then(Value::as_array) {
        for (index, child) in children.iter().enumerate() {
            if child.is_object() {
                module_instances(child, &format!("{base}/child_modules/{index}"), instances);
            }
        }
    }
}

fn show_json_instances(document: &Value) -> Vec<StateInstance> {
    let mut instances = Vec::new();
    if let Some(root) = document
        .get("values")
        .and_then(|values| values.get("root_module"))
        .filter(|root| root.is_object())
    {
        module_instances(root, "/values/root_module", &mut instances);
    }
    instances
}

fn raw_state_instances(document: &Value) -> Vec<StateInstance> {
    let mut instances = Vec::new();
    let Some(resources) = document.get("resources").and_then(Value::as_array) else {
        return instances;
    };
    for (resource_index, entry) in resources.iter().enumerate() {
        let resource_type = is_text(entry.get("type"));
        let name = is_text(entry.get("name"));
        let Some(entries) = entry.get("instances").and_then(Value::as_array) else {
            continue;
        };
        let (Some(resource_type), Some(name)) = (resource_type, name) else {
            continue;
        };
        if entry.get("mode").and_then(Value::as_str) == Some("data") {
            continue;
        }
        for (instance_index, instance) in entries.iter().enumerate() {
            if !instance.is_object() || instance.get("deposed").is_some() {
                continue;
            }
            let Some(attributes) = instance.get("attributes").filter(|v| v.is_object()) else {
                continue;
            };
            instances.push(StateInstance {
                resource_type: resource_type.to_owned(),
                name: name.to_owned(),
                resource: format!(
                    "{resource_type}.{name}{}",
                    raw_index_suffix(instance.get("index_key"))
                ),
                values: attributes.clone(),
                pointer: format!(
                    "/resources/{resource_index}/instances/{instance_index}/attributes"
                ),
            });
        }
    }
    instances
}

fn item(
    file: &str,
    pointer: String,
    resource: &str,
    purl: String,
    version: Option<String>,
) -> InventoryItem {
    InventoryItem {
        importer: IMPORTER_ID.into(),
        file: file.to_owned(),
        pointer,
        resource: resource.to_owned(),
        purl,
        version,
    }
}

fn lambda_items(instance: &StateInstance, file: &str) -> Vec<InventoryItem> {
    if instance.values.get("package_type").and_then(Value::as_str) == Some("Image") {
        return Vec::new();
    }
    let Some(runtime) =
        is_text(instance.values.get("runtime")).filter(|runtime| RUNTIME_ID.is_match(runtime))
    else {
        return Vec::new();
    };
    vec![item(
        file,
        format!("{}/runtime", instance.pointer),
        &instance.resource,
        format!("{AWS_LAMBDA_RUNTIME}{runtime}"),
        Some(runtime.to_owned()),
    )]
}

fn engine_items(instance: &StateInstance, file: &str) -> Vec<InventoryItem> {
    let engine = is_text(instance.values.get("engine"));
    let version = is_text(instance.values.get("engine_version"));
    let (Some(engine), Some(version)) = (engine, version) else {
        return Vec::new();
    };
    let Some((provider, upstream)) = engine_target(&engine.to_lowercase()) else {
        return Vec::new();
    };
    let pointer = format!("{}/engine_version", instance.pointer);
    let mut output = vec![item(
        file,
        pointer.clone(),
        &instance.resource,
        provider.into(),
        Some(version.to_owned()),
    )];
    if let Some(upstream) = upstream {
        output.push(item(
            file,
            pointer,
            &instance.resource,
            upstream.into(),
            Some(version.to_owned()),
        ));
    }
    output
}

fn release_items(
    instance: &StateInstance,
    file: &str,
    field: &str,
    purl: &str,
) -> Vec<InventoryItem> {
    let Some(version) =
        is_text(instance.values.get(field)).filter(|version| RELEASE_VERSION.is_match(version))
    else {
        return Vec::new();
    };
    vec![item(
        file,
        format!("{}/{field}", instance.pointer),
        &instance.resource,
        purl.into(),
        Some(version.to_owned()),
    )]
}

fn function_items(instance: &StateInstance, file: &str) -> Vec<InventoryItem> {
    let Some(runtime) =
        is_text(instance.values.get("runtime")).filter(|runtime| GCP_RUNTIME_ID.is_match(runtime))
    else {
        return Vec::new();
    };
    vec![item(
        file,
        format!("{}/runtime", instance.pointer),
        &instance.resource,
        format!("{GOOGLE_FUNCTIONS_RUNTIME}{runtime}"),
        None,
    )]
}

fn function_v2_items(instance: &StateInstance, file: &str) -> Vec<InventoryItem> {
    let Some(build_config) = instance
        .values
        .get("build_config")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let Some(first) = build_config.first().filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let Some(runtime) =
        is_text(first.get("runtime")).filter(|runtime| GCP_RUNTIME_ID.is_match(runtime))
    else {
        return Vec::new();
    };
    vec![item(
        file,
        format!("{}/build_config/0/runtime", instance.pointer),
        &instance.resource,
        format!("{GOOGLE_FUNCTIONS_RUNTIME}{runtime}"),
        None,
    )]
}

fn azure_stack_items(instance: &StateInstance, file: &str) -> Vec<InventoryItem> {
    let Some(site_config) = instance.values.get("site_config").and_then(Value::as_array) else {
        return Vec::new();
    };
    let Some(site) = site_config.first().filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let Some(application_stack) = site.get("application_stack").and_then(Value::as_array) else {
        return Vec::new();
    };
    let Some(stack) = application_stack.first().filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let mut output = Vec::new();
    for (field, name) in AZURE_STACKS {
        let Some(value) = is_text(stack.get(field)) else {
            continue;
        };
        let version = value.strip_prefix('~').unwrap_or(value);
        if !STACK_VERSION.is_match(version) {
            continue;
        }
        output.push(item(
            file,
            format!(
                "{}/site_config/0/application_stack/0/{field}",
                instance.pointer
            ),
            &instance.resource,
            format!("{AZURE_APP_SERVICE}{name}"),
            Some(version.to_owned()),
        ));
    }
    output
}

fn instance_items(instance: &StateInstance, file: &str) -> Vec<InventoryItem> {
    match instance.resource_type.as_str() {
        "aws_lambda_function" => lambda_items(instance, file),
        "aws_db_instance"
        | "aws_rds_cluster"
        | "aws_elasticache_cluster"
        | "aws_elasticache_replication_group" => engine_items(instance, file),
        "aws_eks_cluster" => release_items(instance, file, "version", AMAZON_EKS),
        "google_container_cluster" => release_items(instance, file, "master_version", GOOGLE_GKE),
        "google_cloudfunctions_function" => function_items(instance, file),
        "google_cloudfunctions2_function" => function_v2_items(instance, file),
        "azurerm_kubernetes_cluster" => {
            release_items(instance, file, "kubernetes_version", AZURE_AKS)
        }
        "azurerm_linux_function_app" => azure_stack_items(instance, file),
        _ => Vec::new(),
    }
}

/// ```typescript
/// isShowJson(document: unknown): document is ShowJsonState
/// ```
pub fn is_show_json(document: &Value) -> bool {
    if !document.is_object() || is_text(document.get("format_version")).is_none() {
        return false;
    }
    let Some(values) = document.get("values").filter(|values| values.is_object()) else {
        return false;
    };
    values.get("root_module").is_some_and(Value::is_object)
}

/// ```typescript
/// isRawState(document: unknown): document is RawState
/// ```
pub fn is_raw_state(document: &Value) -> bool {
    if !document.is_object() || document.get("version").and_then(Value::as_f64) != Some(4.0) {
        return false;
    }
    document
        .get("resources")
        .and_then(Value::as_array)
        .is_some_and(|resources| resources.iter().all(Value::is_object))
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    is_show_json(document) || is_raw_state(document)
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    if is_show_json(document) {
        return show_json_instances(document)
            .iter()
            .flat_map(|instance| instance_items(instance, file))
            .collect();
    }
    if is_raw_state(document) {
        return raw_state_instances(document)
            .iter()
            .flat_map(|instance| instance_items(instance, file))
            .collect();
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
        registries: &["database", "kubernetes", "serverless"],
        detect: detect_import,
        items: items_import,
    }
}

/// Kept for callers that render raw state values through the JS string conversion.
pub fn value_text(value: Option<&Value>) -> String {
    js_string(value)
}
