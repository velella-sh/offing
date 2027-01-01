//! Port of `src/inventory/types.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One deployed thing an export names, with the exact place the claim rests on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryItem {
    pub importer: String,
    pub file: String,
    pub pointer: String,
    pub resource: String,
    pub purl: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl InventoryItem {
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

/// One checked inventory item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InventoryResult {
    pub item: InventoryItem,
    pub check: Value,
}

/// The inventory report returned by `runInventory`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryReport {
    pub schema_version: String,
    pub results: Vec<InventoryResult>,
    pub unrecognized: Vec<String>,
}

/// Turns one export document into items. Reads the given document only.
pub trait InventoryImporter {
    fn id(&self) -> &'static str;
    fn registries(&self) -> &'static [&'static str];
    fn detect(&self, document: &Value, file: &str) -> bool;
    fn items(&self, document: &Value, file: &str) -> Vec<InventoryItem>;
}

/// A function-based importer used by the built-in inventory formats.
#[derive(Clone, Copy)]
pub struct StaticImporter {
    pub id: &'static str,
    pub registries: &'static [&'static str],
    pub detect: fn(&Value, &str) -> bool,
    pub items: fn(&Value, &str) -> Vec<InventoryItem>,
}

impl InventoryImporter for StaticImporter {
    fn id(&self) -> &'static str {
        self.id
    }

    fn registries(&self) -> &'static [&'static str] {
        self.registries
    }

    fn detect(&self, document: &Value, file: &str) -> bool {
        (self.detect)(document, file)
    }

    fn items(&self, document: &Value, file: &str) -> Vec<InventoryItem> {
        (self.items)(document, file)
    }
}
