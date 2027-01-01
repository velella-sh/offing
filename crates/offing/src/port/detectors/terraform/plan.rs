//! Port of `src/detectors/terraform/plan.ts`.

use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::sync::LazyLock;

use crate::port::required::{js_number, js_trim};

pub const MAXIMUM_INPUT_BYTES: usize = 10 * 1024 * 1024;
const MAXIMUM_DECLARATIONS: usize = 500;
const MAXIMUM_DEPTH: usize = 10;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerraformPlanCliDeclaration {
    pub kind: String,
    pub value: String,
    pub pointer: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerraformPlanProviderDeclaration {
    pub kind: String,
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub value: String,
    pub pointer: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerraformPlanEngineDeclaration {
    pub kind: String,
    pub resource: String,
    pub name: String,
    pub engine: String,
    pub value: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TerraformPlanDeclaration {
    // `untagged` ignores unknown fields. Keep the variants with the most required
    // fields first so a full engine/provider object is not read as a CLI object.
    Engine(TerraformPlanEngineDeclaration),
    Provider(TerraformPlanProviderDeclaration),
    Cli(TerraformPlanCliDeclaration),
}

impl TerraformPlanDeclaration {
    pub fn kind(&self) -> &str {
        match self {
            Self::Cli(item) => &item.kind,
            Self::Provider(item) => &item.kind,
            Self::Engine(item) => &item.kind,
        }
    }

    pub fn pointer(&self) -> &str {
        match self {
            Self::Cli(item) => &item.pointer,
            Self::Provider(item) => &item.pointer,
            Self::Engine(item) => item.pointer.as_deref().unwrap_or(""),
        }
    }
}

fn is_record(value: &Value) -> bool {
    value.is_object()
}

fn record_at(value: Option<&Value>) -> Option<&Map<String, Value>> {
    value.and_then(Value::as_object)
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|value| value != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn extract_string_or_number(value: Option<&Value>) -> Option<String> {
    let value = value?;
    if let Some(text) = value.as_str() {
        let trimmed = js_trim(text);
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
    }
    if let Some(number) = value.as_f64()
        && !value.is_string()
        && !value.is_boolean()
        && !value.is_null()
    {
        return Some(js_number(number));
    }
    None
}

fn string_field(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_default()
}

fn declare_engine(
    address: &str,
    resource_type: &str,
    name: &str,
    values: Option<&Map<String, Value>>,
    pointer: &str,
    seen: &mut HashSet<String>,
) -> Option<TerraformPlanEngineDeclaration> {
    if address.is_empty() || values.is_none() || seen.contains(address) {
        return None;
    }
    let values = values?;
    let engine = extract_string_or_number(values.get("engine"))?;
    let engine_version = extract_string_or_number(values.get("engine_version"))?;
    seen.insert(address.to_owned());
    Some(TerraformPlanEngineDeclaration {
        kind: "engine_version".to_owned(),
        resource: resource_type.to_owned(),
        name: name.to_owned(),
        engine,
        value: engine_version,
        address: address.to_owned(),
        pointer: Some(pointer.to_owned()),
    })
}

fn engine_from_planned_resource(
    res: Option<&Value>,
    seen: &mut HashSet<String>,
) -> Option<TerraformPlanEngineDeclaration> {
    let res = res?.as_object()?;
    let address = string_field(res.get("address"));
    let values = res.get("values").and_then(Value::as_object);
    declare_engine(
        &address,
        &string_field(res.get("type")),
        &string_field(res.get("name")),
        values,
        &address,
        seen,
    )
}

fn collect_resources_from_module(
    module_obj: Option<&Value>,
    depth: usize,
    seen: &mut HashSet<String>,
    declarations: &mut Vec<TerraformPlanDeclaration>,
) {
    if depth > MAXIMUM_DEPTH
        || declarations.len() >= MAXIMUM_DECLARATIONS
        || !module_obj.is_some_and(is_record)
    {
        return;
    }
    let empty = Map::new();
    let module_obj = module_obj.and_then(Value::as_object).unwrap_or(&empty);
    if let Some(resources) = module_obj.get("resources").and_then(Value::as_array) {
        for res in resources {
            if declarations.len() >= MAXIMUM_DECLARATIONS {
                break;
            }
            if let Some(declaration) = engine_from_planned_resource(Some(res), seen) {
                declarations.push(TerraformPlanDeclaration::Engine(declaration));
            }
        }
    }
    if let Some(children) = module_obj.get("child_modules").and_then(Value::as_array) {
        for child in children {
            if declarations.len() >= MAXIMUM_DECLARATIONS {
                break;
            }
            collect_resources_from_module(Some(child), depth + 1, seen, declarations);
        }
    }
}

fn collect_cli_version(
    data: &Map<String, Value>,
    declarations: &mut Vec<TerraformPlanDeclaration>,
) {
    if let Some(version) = extract_string_or_number(data.get("terraform_version")) {
        declarations.push(TerraformPlanDeclaration::Cli(TerraformPlanCliDeclaration {
            kind: "cli_version".to_owned(),
            value: version,
            pointer: "/terraform_version".to_owned(),
        }));
    }
}

fn collect_provider_configs(
    data: &Map<String, Value>,
    configuration: Option<&Map<String, Value>>,
    declarations: &mut Vec<TerraformPlanDeclaration>,
) {
    let configuration_provider = configuration.and_then(|config| config.get("provider_config"));
    let provider_config =
        record_at(configuration_provider).or_else(|| record_at(data.get("provider_config")));
    let Some(provider_config) = provider_config else {
        return;
    };
    let from_configuration = configuration_provider.is_some_and(js_truthy);
    for (key, config) in provider_config {
        if declarations.len() >= MAXIMUM_DECLARATIONS {
            break;
        }
        let Some(config) = config.as_object() else {
            continue;
        };
        let Some(constraint) = extract_string_or_number(config.get("version_constraint"))
            .or_else(|| extract_string_or_number(config.get("version")))
        else {
            continue;
        };
        let provider_name = match config.get("name").and_then(Value::as_str) {
            Some(name) => name.to_owned(),
            None => key.split('.').next().unwrap_or("").to_owned(),
        };
        let full_name = extract_string_or_number(config.get("full_name"))
            .or_else(|| extract_string_or_number(config.get("source")));
        let pointer = if from_configuration {
            format!("/configuration/provider_config/{key}")
        } else {
            format!("/provider_config/{key}")
        };
        declarations.push(TerraformPlanDeclaration::Provider(
            TerraformPlanProviderDeclaration {
                kind: "provider_version".to_owned(),
                provider: provider_name,
                source: full_name,
                value: constraint,
                pointer,
            },
        ));
    }
}

fn requirement_constraint(req: &Map<String, Value>) -> Option<String> {
    if let Some(constraints) = req.get("version_constraints").and_then(Value::as_array)
        && !constraints.is_empty()
    {
        return extract_string_or_number(constraints.first());
    }
    extract_string_or_number(req.get("version_constraint"))
}

fn provider_declared(declarations: &[TerraformPlanDeclaration], key: &str) -> bool {
    declarations.iter().any(|declaration| match declaration {
        TerraformPlanDeclaration::Provider(item) => {
            item.kind == "provider_version" && item.provider == key
        }
        _ => false,
    })
}

fn collect_provider_requirements(
    configuration: Option<&Map<String, Value>>,
    declarations: &mut Vec<TerraformPlanDeclaration>,
) {
    let Some(provider_requirements) =
        configuration.and_then(|config| record_at(config.get("provider_requirements")))
    else {
        return;
    };
    for (key, requirement) in provider_requirements {
        if declarations.len() >= MAXIMUM_DECLARATIONS {
            break;
        }
        let Some(requirement) = requirement.as_object() else {
            continue;
        };
        let Some(constraint) = requirement_constraint(requirement) else {
            continue;
        };
        if provider_declared(declarations, key) {
            continue;
        }
        let source = extract_string_or_number(requirement.get("source"));
        declarations.push(TerraformPlanDeclaration::Provider(
            TerraformPlanProviderDeclaration {
                kind: "provider_version".to_owned(),
                provider: key.clone(),
                source,
                value: constraint,
                pointer: format!("/configuration/provider_requirements/{key}"),
            },
        ));
    }
}

fn engine_from_resource_change(
    rc: Option<&Value>,
    index: usize,
    seen: &mut HashSet<String>,
) -> Option<TerraformPlanEngineDeclaration> {
    let rc = rc?.as_object()?;
    let after = rc
        .get("change")
        .and_then(Value::as_object)
        .and_then(|change| change.get("after"))
        .and_then(Value::as_object);
    declare_engine(
        &string_field(rc.get("address")),
        &string_field(rc.get("type")),
        &string_field(rc.get("name")),
        after,
        &format!("/resource_changes/{index}/change/after"),
        seen,
    )
}

fn collect_resource_changes(
    resource_changes: &[Value],
    seen: &mut HashSet<String>,
    declarations: &mut Vec<TerraformPlanDeclaration>,
) {
    for (index, change) in resource_changes.iter().enumerate() {
        if declarations.len() >= MAXIMUM_DECLARATIONS {
            break;
        }
        if let Some(declaration) = engine_from_resource_change(Some(change), index, seen) {
            declarations.push(TerraformPlanDeclaration::Engine(declaration));
        }
    }
}

static JSON_STRING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""(?:[^"\\]|\\.)*""#).expect("json string regex"));

/// The first 1-based line where each JSON string appears.
pub fn json_string_lines(contents: &str) -> IndexMap<String, usize> {
    let mut lines = IndexMap::new();
    let mut line = 1usize;
    let mut consumed = 0usize;
    for matched in JSON_STRING.find_iter(contents) {
        let index = matched.start();
        for byte in contents.as_bytes()[consumed..index].iter() {
            if *byte == b'\n' {
                line += 1;
            }
        }
        consumed = index;
        if let Ok(Value::String(value)) = serde_json::from_str::<Value>(matched.as_str())
            && !lines.contains_key(&value)
        {
            lines.insert(value, line);
        }
    }
    lines
}

/// The line where a plan declaration's JSON pointer or resource address is written, or 1 when not found.
pub fn plan_declaration_line(
    lines: &IndexMap<String, usize>,
    declaration: &TerraformPlanDeclaration,
) -> usize {
    let needle = match declaration {
        TerraformPlanDeclaration::Engine(engine) => engine.address.clone(),
        other => {
            let pointer = other.pointer();
            let start = pointer.rfind('/').map(|index| index + 1).unwrap_or(0);
            pointer[start..].to_owned()
        }
    };
    lines.get(&needle).copied().unwrap_or(1)
}

/// Parse declarations from `terraform show -json` string output.
pub fn parse_terraform_plan_json(contents: &str) -> Vec<TerraformPlanDeclaration> {
    if contents.encode_utf16().count() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Ok(data) = serde_json::from_str::<Value>(contents) else {
        return Vec::new();
    };
    let Some(data) = data.as_object() else {
        return Vec::new();
    };
    let mut declarations: Vec<TerraformPlanDeclaration> = Vec::new();
    let configuration = record_at(data.get("configuration"));
    collect_cli_version(data, &mut declarations);
    collect_provider_configs(data, configuration, &mut declarations);
    collect_provider_requirements(configuration, &mut declarations);
    let mut seen_addresses = HashSet::new();
    let root_module = data
        .get("planned_values")
        .and_then(Value::as_object)
        .and_then(|values| values.get("root_module"));
    if root_module.is_some_and(is_record) {
        collect_resources_from_module(root_module, 0, &mut seen_addresses, &mut declarations);
    }
    if let Some(changes) = data.get("resource_changes").and_then(Value::as_array) {
        collect_resource_changes(changes, &mut seen_addresses, &mut declarations);
    }
    declarations
}
