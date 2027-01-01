//! Port of `src/inventory/aws-rds.ts`.

use serde_json::Value;

use super::types::{InventoryItem, StaticImporter};

const DOCUMENTS: [(&str, &str); 3] = [
    ("DBInstances", "DBInstanceIdentifier"),
    ("DBClusters", "DBClusterIdentifier"),
    ("CacheClusters", "CacheClusterId"),
];

struct EngineTarget {
    aws: &'static str,
    upstream: Option<&'static str>,
}

fn engine_target(engine: &str) -> Option<EngineTarget> {
    Some(match engine {
        "postgres" => EngineTarget {
            aws: "pkg:generic/aws-rds/postgres",
            upstream: Some("pkg:generic/postgresql"),
        },
        "mysql" => EngineTarget {
            aws: "pkg:generic/aws-rds/mysql",
            upstream: Some("pkg:generic/mysql"),
        },
        "aurora-postgresql" => EngineTarget {
            aws: "pkg:generic/aws-aurora/postgresql",
            upstream: Some("pkg:generic/postgresql"),
        },
        "aurora-mysql" | "aurora" => EngineTarget {
            aws: "pkg:generic/aws-aurora/mysql",
            upstream: None,
        },
        "redis" => EngineTarget {
            aws: "pkg:generic/aws-elasticache/redis",
            upstream: Some("pkg:generic/redis"),
        },
        _ => return None,
    })
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

/// ```typescript
/// isObjectArray(value: unknown): value is Record<string, unknown>[]
/// ```
pub fn is_object_array(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_array)
        .is_some_and(|items| items.iter().all(Value::is_object))
}

/// ```typescript
/// hasAwsShape(document: unknown): boolean
/// ```
pub fn has_aws_shape(document: &Value) -> bool {
    if !document.is_object() {
        return false;
    }
    DOCUMENTS
        .iter()
        .any(|(key, _)| is_object_array(document.get(*key)))
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(document: &Value) -> bool {
    has_aws_shape(document)
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    if !document.is_object() {
        return Vec::new();
    }
    let mut output = Vec::new();
    for (key, identifier_field) in DOCUMENTS {
        let Some(entries) = document.get(key) else {
            continue;
        };
        if !is_object_array(Some(entries)) {
            continue;
        }
        let entries = entries.as_array().cloned().unwrap_or_default();
        for (index, entry) in entries.iter().enumerate() {
            let engine = entry.get("Engine").and_then(Value::as_str);
            let version = entry
                .get("EngineVersion")
                .and_then(Value::as_str)
                .filter(|version| !version.is_empty());
            let resource = entry
                .get(identifier_field)
                .and_then(Value::as_str)
                .filter(|resource| !resource.is_empty());
            let (Some(engine), Some(version), Some(resource)) = (engine, version, resource) else {
                continue;
            };
            let Some(target) = engine_target(&engine.to_lowercase()) else {
                continue;
            };
            let pointer = format!("/{key}/{index}/EngineVersion");
            output.push(InventoryItem {
                importer: "aws-rds".into(),
                file: file.to_owned(),
                pointer: pointer.clone(),
                resource: resource.to_owned(),
                purl: target.aws.into(),
                version: Some(version.to_owned()),
            });
            if let Some(upstream) = target.upstream {
                output.push(InventoryItem {
                    importer: "aws-rds".into(),
                    file: file.to_owned(),
                    pointer,
                    resource: resource.to_owned(),
                    purl: upstream.into(),
                    version: Some(version.to_owned()),
                });
            }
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
        id: "aws-rds",
        registries: &["database"],
        detect: detect_import,
        items: items_import,
    }
}
