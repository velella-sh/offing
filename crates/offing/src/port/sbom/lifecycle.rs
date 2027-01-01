//! Port of `src/sbom/lifecycle.ts`.

use serde_json::Value;
use velella_ebb::data::load::BUNDLED_ECOSYSTEMS;
use velella_ebb::registry::validate_registry_v2;

use crate::port::ebb_data::{CoreActiveData, get_active_data};
use crate::port::required::{CoreResult, JsError};

fn registry_rules(document: &Value) -> CoreResult<Vec<Value>> {
    validate_registry_v2(document).map_err(|error| JsError::error(error.message))?;
    Ok(document
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

/// All bundled lifecycle registry rules, read from the active data source.
pub fn lifecycle_rules() -> CoreResult<Vec<Value>> {
    lifecycle_rules_from_active(None)
}

/// Rules from an optional active data source, otherwise the active data.
pub fn lifecycle_rules_from_active(data: Option<&CoreActiveData>) -> CoreResult<Vec<Value>> {
    let mut rules = Vec::new();
    match data {
        Some(active) => {
            for ecosystem in BUNDLED_ECOSYSTEMS {
                let document = active.read(&format!("registry/{ecosystem}.json"))?;
                rules.extend(registry_rules(&document)?);
            }
        }
        None => {
            let active = get_active_data()?;
            for ecosystem in BUNDLED_ECOSYSTEMS {
                let document = active.read(&format!("registry/{ecosystem}.json"))?;
                rules.extend(registry_rules(&document)?);
            }
        }
    }
    Ok(rules)
}

/// ```typescript
/// lifecyclePackageRules(rules: readonly RegistryV2Rule[]): RegistryV2Rule[]
/// ```
pub fn lifecycle_package_rules(rules: &[Value]) -> Vec<Value> {
    rules
        .iter()
        .filter(|rule| {
            !rule
                .get("usage")
                .and_then(Value::as_array)
                .is_some_and(|usage| {
                    usage
                        .iter()
                        .any(|item| item.get("kind").and_then(Value::as_str) == Some("symbol"))
                })
        })
        .cloned()
        .collect()
}
