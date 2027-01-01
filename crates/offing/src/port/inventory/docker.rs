//! Port of `src/inventory/docker.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use velella_ebb::purl::{PackageUrl, format_purl};

use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::required::{js_number, js_trim};

use super::types::{InventoryItem, StaticImporter};

const BASE_NAME_LABEL: &str = "org.opencontainers.image.base.name";
const VERSION_LABEL: &str = "org.opencontainers.image.version";

static IMAGE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^sha256:[0-9a-f]{64}$").expect("image id"));
static VERSION_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^v?\d+(?:\.\d+){0,2}(?:-[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?$")
        .expect("version value")
});

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub value: Value,
    pub base: String,
}

/// ```typescript
/// documentEntries(document: unknown): Entry[] | undefined
/// ```
pub fn document_entries(document: &Value) -> Option<Vec<Entry>> {
    if document.is_object() {
        return Some(vec![Entry {
            value: document.clone(),
            base: String::new(),
        }]);
    }
    if let Some(entries) = document.as_array() {
        if entries.is_empty() || !entries.iter().all(Value::is_object) {
            return None;
        }
        return Some(
            entries
                .iter()
                .enumerate()
                .map(|(index, value)| Entry {
                    value: value.clone(),
                    base: format!("/{index}"),
                })
                .collect(),
        );
    }
    if let Some(text) = document.as_str() {
        let lines: Vec<&str> = text
            .split('\n')
            .map(|line| js_trim(line.strip_suffix('\r').unwrap_or(line)))
            .filter(|line| !line.is_empty())
            .collect();
        if lines.is_empty() {
            return None;
        }
        let mut parsed = Vec::new();
        for line in lines {
            let value = crate::port::offing_error::js_json_parse(line).ok()?;
            if !value.is_object() {
                return None;
            }
            parsed.push(value);
        }
        return Some(
            parsed
                .into_iter()
                .enumerate()
                .map(|(index, value)| Entry {
                    value,
                    base: format!("/{index}"),
                })
                .collect(),
        );
    }
    None
}

/// ```typescript
/// isInspectEntry(value: UnknownRecord): boolean
/// ```
pub fn is_inspect_entry(value: &Value) -> bool {
    value.is_object()
        && value.get("Id").is_some_and(Value::is_string)
        && value.get("Config").is_some_and(|config| {
            config.is_object() && config.get("Image").is_some_and(Value::is_string)
        })
        && value.get("State").is_some_and(Value::is_object)
}

/// ```typescript
/// isComposeEntry(value: UnknownRecord): boolean
/// ```
pub fn is_compose_entry(value: &Value) -> bool {
    value
        .get("Service")
        .and_then(Value::as_str)
        .is_some_and(|service| !service.is_empty())
        && value
            .get("Image")
            .and_then(Value::as_str)
            .is_some_and(|image| !image.is_empty())
}

/// ```typescript
/// detect(document: unknown): boolean
/// ```
pub fn detect(document: &Value) -> bool {
    let Some(entries) = document_entries(document) else {
        return false;
    };
    entries.iter().all(|entry| is_inspect_entry(&entry.value))
        || entries.iter().all(|entry| is_compose_entry(&entry.value))
}

fn image_purl(image: &Value) -> String {
    let registry = image
        .get("registry")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let repository = image
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let path = if registry == "docker.io" {
        repository.to_owned()
    } else {
        format!("{registry}/{repository}")
    };
    let (namespace, name) = match path.rfind('/') {
        Some(index) => (Some(path[..index].to_owned()), path[index + 1..].to_owned()),
        None => (None, path.clone()),
    };
    let url = PackageUrl {
        kind: "docker".into(),
        namespace,
        name,
        version: None,
        qualifiers: None,
        subpath: None,
    };
    format_purl(&url).unwrap_or_else(|_| format!("pkg:docker/{path}"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedImage {
    pub purl: String,
    pub version: Option<String>,
    pub id_only: bool,
}

/// ```typescript
/// parseImage(value: string): ParsedImage | undefined
/// ```
pub fn parse_image(value: &str) -> Option<ParsedImage> {
    if IMAGE_ID.is_match(value) {
        return Some(ParsedImage {
            purl: "pkg:docker/image-id".into(),
            version: Some(value.to_owned()),
            id_only: true,
        });
    }
    let image = parse_image_reference(value).ok().flatten()?;
    let tag = image.get("tag").and_then(Value::as_str);
    let version = tag
        .filter(|tag| VERSION_VALUE.is_match(tag))
        .map(str::to_owned);
    Some(ParsedImage {
        purl: image_purl(&image),
        version,
        id_only: false,
    })
}

fn to_item(file: &str, pointer: &str, resource: &str, image: &ParsedImage) -> InventoryItem {
    InventoryItem {
        importer: "docker".into(),
        file: file.to_owned(),
        pointer: pointer.to_owned(),
        resource: resource.to_owned(),
        purl: image.purl.clone(),
        version: image.version.clone(),
    }
}

/// ```typescript
/// containerName(value: UnknownRecord): string | undefined
/// ```
pub fn container_name(value: &Value) -> Option<String> {
    let name = value.get("Name").and_then(Value::as_str)?;
    let name = name.trim_start_matches('/');
    (!name.is_empty()).then(|| name.to_owned())
}

fn inspect_items(entry: &Entry, file: &str) -> Vec<InventoryItem> {
    let Some(config) = entry
        .value
        .get("Config")
        .filter(|config| config.is_object())
    else {
        return Vec::new();
    };
    let Some(resource) = container_name(&entry.value) else {
        return Vec::new();
    };
    let mut output = Vec::new();
    let image = config
        .get("Image")
        .and_then(Value::as_str)
        .and_then(parse_image);
    if let Some(image) = &image {
        output.push(to_item(
            file,
            &format!("{}/Config/Image", entry.base),
            &resource,
            image,
        ));
    }
    let Some(labels) = config.get("Labels").filter(|labels| labels.is_object()) else {
        return output;
    };
    if let Some(base_name) = labels.get(BASE_NAME_LABEL).and_then(Value::as_str)
        && let Some(base) = parse_image(base_name)
    {
        output.push(to_item(
            file,
            &format!("{}/Config/Labels/{BASE_NAME_LABEL}", entry.base),
            &resource,
            &base,
        ));
    }
    if let Some(label_version) = labels.get(VERSION_LABEL).and_then(Value::as_str)
        && let Some(image) = &image
        && !image.id_only
        && VERSION_VALUE.is_match(label_version)
    {
        output.push(InventoryItem {
            importer: "docker".into(),
            file: file.to_owned(),
            pointer: format!("{}/Config/Labels/{VERSION_LABEL}", entry.base),
            resource,
            purl: image.purl.clone(),
            version: Some(label_version.to_owned()),
        });
    }
    output
}

fn compose_items(entry: &Entry, file: &str) -> Vec<InventoryItem> {
    let Some(service) = entry.value.get("Service").and_then(Value::as_str) else {
        return Vec::new();
    };
    let Some(image_value) = entry.value.get("Image").and_then(Value::as_str) else {
        return Vec::new();
    };
    let Some(image) = parse_image(image_value) else {
        return Vec::new();
    };
    vec![to_item(
        file,
        &format!("{}/Image", entry.base),
        service,
        &image,
    )]
}

/// ```typescript
/// items(document: unknown, file: string): InventoryItem[]
/// ```
pub fn items(document: &Value, file: &str) -> Vec<InventoryItem> {
    let Some(entries) = document_entries(document) else {
        return Vec::new();
    };
    if entries.iter().all(|entry| is_compose_entry(&entry.value)) {
        return entries
            .iter()
            .flat_map(|entry| compose_items(entry, file))
            .collect();
    }
    if entries.iter().all(|entry| is_inspect_entry(&entry.value)) {
        return entries
            .iter()
            .flat_map(|entry| inspect_items(entry, file))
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
        id: "docker",
        registries: &["container"],
        detect: detect_import,
        items: items_import,
    }
}

/// Kept for API parity with the placeholders that formatted image ids as numbers.
pub fn _number_text(value: f64) -> String {
    js_number(value)
}
