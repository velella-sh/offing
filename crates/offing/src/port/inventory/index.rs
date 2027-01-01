//! Port of `src/inventory/index.ts`.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::port::check_dependency::create_dependency_checker;
use crate::port::collation::locale_compare;
use crate::port::ebb_data::load_data_file;
use crate::port::offing_error::{PortError, PortResult, js_json_parse};
use crate::port::required::JsError;

use super::types::{
    InventoryImporter, InventoryItem, InventoryReport, InventoryResult, StaticImporter,
};

fn from_js(error: JsError) -> PortError {
    PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

/// Every built-in inventory importer, in the documented order.
pub fn inventory_importers() -> Vec<StaticImporter> {
    vec![
        super::k8s_workloads::importer(),
        super::k8s_cluster::importer(),
        super::os_release::importer(),
        super::docker::importer(),
        super::aws_rds::importer(),
        super::aws_lambda::importer(),
        super::gcp::importer(),
        super::azure::importer(),
        super::terraform_state::importer(),
        super::aws_eks::importer(),
    ]
}

/// ```typescript
/// parseExport(text: string): unknown
/// ```
pub fn parse_export(text: &str) -> Value {
    js_json_parse(text).unwrap_or_else(|_| Value::String(text.to_owned()))
}

/// ```typescript
/// rulesFor(registries: readonly string[]): Promise<RegistryV2Rule[]>
/// ```
pub fn rules_for(registries: &[String]) -> PortResult<Vec<Value>> {
    let mut unique: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for name in registries {
        if seen.insert(name.clone()) {
            unique.push(name.clone());
        }
    }
    unique.sort_by(|left, right| locale_compare(left, right));
    let mut rules = Vec::new();
    for name in unique {
        let document = load_data_file(&format!("registry/{name}.json")).map_err(from_js)?;
        if let Some(items) = document.get("rules").and_then(Value::as_array) {
            rules.extend(items.iter().cloned());
        }
    }
    Ok(rules)
}

/// ```typescript
/// runInventory(files: readonly string[], importers: readonly InventoryImporter[] = inventoryImporters, only?: string): Promise<InventoryReport>
/// ```
pub fn run_inventory(
    files: &[String],
    importers: &[&dyn InventoryImporter],
    only: Option<&str>,
) -> PortResult<InventoryReport> {
    let mut results: Vec<InventoryResult> = Vec::new();
    let mut unrecognized: Vec<String> = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(file).map_err(|error| {
            PortError::plain(crate::port::offing_error::node_fs_error(&error, "open", file).message)
        })?;
        let document = parse_export(&text);
        let importer = importers.iter().find(|candidate| {
            (only.is_none() || Some(candidate.id()) == only) && candidate.detect(&document, file)
        });
        let Some(importer) = importer else {
            unrecognized.push(file.clone());
            continue;
        };
        let registry_names: Vec<String> = importer
            .registries()
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        let rules = rules_for(&registry_names)?;
        let check = create_dependency_checker(&rules);
        for item in importer.items(&document, file) {
            let mut input = Map::new();
            input.insert("purl".into(), Value::String(item.purl.clone()));
            if let Some(version) = &item.version {
                input.insert("version".into(), Value::String(version.clone()));
            }
            let checked = check(&Value::Object(input))?;
            results.push(InventoryResult {
                item,
                check: checked,
            });
        }
    }
    results.sort_by(|left, right| {
        let by_file = locale_compare(&left.item.file, &right.item.file);
        if by_file.is_eq() {
            locale_compare(&left.item.pointer, &right.item.pointer)
        } else {
            by_file
        }
    });
    Ok(InventoryReport {
        schema_version: "offing.inventory.v1".into(),
        results,
        unrecognized,
    })
}

/// Convenience wrapper that runs a report over the built-in importers.
pub fn run_built_in_inventory(files: &[String], only: Option<&str>) -> PortResult<InventoryReport> {
    let importers = inventory_importers();
    let refs: Vec<&dyn InventoryImporter> = importers
        .iter()
        .map(|importer| importer as &dyn InventoryImporter)
        .collect();
    run_inventory(files, &refs, only)
}

/// Keep the item conversion available to tests that only need one item.
pub fn item_to_value(item: &InventoryItem) -> Value {
    item.to_value()
}
