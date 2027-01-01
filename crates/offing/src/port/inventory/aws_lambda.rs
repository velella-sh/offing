//! Port of `src/inventory/aws-lambda.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::types::{InventoryItem, StaticImporter};

const AWS_LAMBDA_PURL_PREFIX: &str = "pkg:generic/aws-lambda-runtime/";
const IMPORTER_ID: &str = "aws-lambda";

static RUNTIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*$").expect("runtime"));

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

/// ```typescript
/// isPage(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_page(value: &Value) -> bool {
    let Some(functions) = value.get("Functions").and_then(Value::as_array) else {
        return false;
    };
    value.is_object()
        && functions.iter().all(|entry| {
            entry.is_object() && entry.get("FunctionName").is_some_and(Value::is_string)
        })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub page: Value,
    pub prefix: String,
}

/// ```typescript
/// pages(document: unknown)
/// ```
pub fn pages(document: &Value) -> Vec<Page> {
    if is_page(document) {
        return vec![Page {
            page: document.clone(),
            prefix: String::new(),
        }];
    }
    let Some(entries) = document.as_array() else {
        return Vec::new();
    };
    if entries.is_empty() || !entries.iter().all(is_page) {
        return Vec::new();
    }
    entries
        .iter()
        .enumerate()
        .map(|(index, page)| Page {
            page: page.clone(),
            prefix: format!("/{index}"),
        })
        .collect()
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    !pages(document).is_empty()
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let mut output = Vec::new();
    for page in pages(document) {
        let Some(functions) = page.page.get("Functions").and_then(Value::as_array) else {
            continue;
        };
        for (index, entry) in functions.iter().enumerate() {
            if !entry.is_object() {
                continue;
            }
            let Some(name) = entry
                .get("FunctionName")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
            else {
                continue;
            };
            if entry.get("PackageType").and_then(Value::as_str) == Some("Image") {
                continue;
            }
            let Some(runtime) = entry.get("Runtime").and_then(Value::as_str) else {
                continue;
            };
            if !RUNTIME.is_match(runtime) {
                continue;
            }
            output.push(InventoryItem {
                importer: IMPORTER_ID.into(),
                file: file.to_owned(),
                pointer: format!("{}/Functions/{index}/Runtime", page.prefix),
                resource: name.to_owned(),
                purl: format!("{AWS_LAMBDA_PURL_PREFIX}{runtime}"),
                version: Some(runtime.to_owned()),
            });
        }
    }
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
        id: IMPORTER_ID,
        registries: &["serverless"],
        detect: detect_import,
        items: items_import,
    }
}
