//! Port of `src/detectors/swift/parse-xcode-project.ts`.

use crate::port::required::CoreResult;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

pub const MAXIMUM_PROJECT_BYTES: usize = 16 * 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
const APPLICATION_PRODUCT_TYPE: &str = "com.apple.product-type.application";

static NUMERIC_DEPLOYMENT_TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+(?:\.[0-9]+)*$").expect("deployment target"));
static OBJECT_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\t\t([0-9A-Fa-f]{24})(?: /\*.*\*/)? = \{$").expect("object start")
});
static OBJECT_END: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\t\t\};$").expect("object end"));
static FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^\t\t\t(isa|productType|buildConfigurationList) = "?([^";\s/]*)"?(?: /\*.*\*/)?;$"#,
    )
    .expect("field")
});
static LIST_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\t\t\tbuildConfigurations = \($").expect("list start"));
static LIST_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\t\t\t\);$").expect("list end"));
static LIST_ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\t\t\t\t([0-9A-Fa-f]{24})(?: /\*.*\*/)?,$").expect("list item"));
static DEPLOYMENT_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\t\t\t\tIPHONEOS_DEPLOYMENT_TARGET = "?([^";]*)"?;$"#)
        .expect("deployment target")
});

#[derive(Clone, Default)]
struct ProjectObject {
    isa: Option<String>,
    product_type: Option<String>,
    build_configuration_list: Option<String>,
    build_configurations: Vec<String>,
    deployment_targets: Vec<Value>,
}

fn object_json(object: &ProjectObject) -> Value {
    let mut map = serde_json::Map::new();
    if let Some(isa) = &object.isa {
        map.insert("isa".into(), Value::String(isa.clone()));
    }
    if let Some(product_type) = &object.product_type {
        map.insert("productType".into(), Value::String(product_type.clone()));
    }
    if let Some(list) = &object.build_configuration_list {
        map.insert("buildConfigurationList".into(), Value::String(list.clone()));
    }
    map.insert(
        "buildConfigurations".into(),
        Value::Array(
            object
                .build_configurations
                .iter()
                .map(|id| Value::String(id.clone()))
                .collect(),
        ),
    );
    map.insert(
        "deploymentTargets".into(),
        Value::Array(object.deployment_targets.clone()),
    );
    Value::Object(map)
}

pub fn project_objects(lines: &[String]) -> Value {
    let mut objects: IndexMap<String, ProjectObject> = IndexMap::new();
    let mut ambiguous: HashSet<String> = HashSet::new();
    let mut index = 0usize;
    while index < lines.len() {
        let Some(start) = OBJECT_START.captures(&lines[index]) else {
            index += 1;
            continue;
        };
        let Some(body) = read_object_body(lines, index + 1) else {
            return Value::Object(serde_json::Map::new());
        };
        index = body.1;
        let identifier = start.get(1).map_or("", |m| m.as_str()).to_owned();
        if objects.contains_key(&identifier) {
            ambiguous.insert(identifier.clone());
        }
        objects.insert(identifier, body.0);
        index += 1;
    }
    for identifier in ambiguous {
        objects.shift_remove(&identifier);
    }
    let mut map = serde_json::Map::new();
    for (identifier, object) in objects {
        map.insert(identifier, object_json(&object));
    }
    Value::Object(map)
}

fn read_object_body(lines: &[String], from: usize) -> Option<(ProjectObject, usize)> {
    let mut object = ProjectObject::default();
    let mut in_list = false;
    for (index, line) in lines.iter().enumerate().skip(from) {
        if OBJECT_END.is_match(line) {
            return if in_list { None } else { Some((object, index)) };
        }
        if in_list {
            if LIST_END.is_match(line) {
                in_list = false;
            } else if let Some(item) = LIST_ITEM.captures(line) {
                object
                    .build_configurations
                    .push(item.get(1).map_or("", |m| m.as_str()).to_owned());
            }
        } else if LIST_START.is_match(line) {
            in_list = true;
        } else {
            read_object_line(&mut object, line, index + 1);
        }
    }
    None
}

fn assign_field(object: &mut ProjectObject, name: &str, value: &str) {
    match name {
        "isa" => object.isa = Some(value.to_owned()),
        "productType" => object.product_type = Some(value.to_owned()),
        _ => object.build_configuration_list = Some(value.to_owned()),
    }
}

fn read_object_line(object: &mut ProjectObject, line: &str, line_number: usize) {
    if let Some(field) = FIELD.captures(line) {
        assign_field(
            object,
            field.get(1).map_or("", |m| m.as_str()),
            field.get(2).map_or("", |m| m.as_str()),
        );
        return;
    }
    if let Some(deployment) = DEPLOYMENT_TARGET.captures(line)
        && line.encode_utf16().count() <= MAXIMUM_LINE_LENGTH
    {
        object.deployment_targets.push(json!({
            "value": deployment.get(1).map_or("", |m| m.as_str()),
            "line": line_number as f64,
        }));
    }
}

pub fn parse_xcode_project_ios_deployment_targets(contents: &str) -> CoreResult<Vec<Value>> {
    if contents.len() > MAXIMUM_PROJECT_BYTES {
        return Ok(Vec::new());
    }
    let lines: Vec<String> = contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect();
    let objects_value = project_objects(&lines);
    let objects = objects_value.as_object().cloned().unwrap_or_default();
    let mut declarations = Vec::new();
    for target in objects.values() {
        if target.get("isa").and_then(Value::as_str) != Some("PBXNativeTarget")
            || target.get("productType").and_then(Value::as_str) != Some(APPLICATION_PRODUCT_TYPE)
        {
            continue;
        }
        let list_id = target
            .get("buildConfigurationList")
            .and_then(Value::as_str)
            .unwrap_or("");
        let Some(configuration_list) = objects.get(list_id) else {
            continue;
        };
        if configuration_list.get("isa").and_then(Value::as_str) != Some("XCConfigurationList") {
            continue;
        }
        let configurations = configuration_list
            .get("buildConfigurations")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for identifier in configurations {
            let Some(id) = identifier.as_str() else {
                continue;
            };
            let Some(configuration) = objects.get(id) else {
                continue;
            };
            if configuration.get("isa").and_then(Value::as_str) != Some("XCBuildConfiguration") {
                continue;
            }
            for declaration in configuration
                .get("deploymentTargets")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let value = declaration
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if NUMERIC_DEPLOYMENT_TARGET.is_match(value) {
                    declarations.push(declaration.clone());
                }
            }
        }
    }
    declarations.sort_by(|left, right| {
        left.get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
            .partial_cmp(&right.get("line").and_then(Value::as_f64).unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(declarations)
}
