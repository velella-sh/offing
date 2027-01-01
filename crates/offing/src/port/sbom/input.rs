//! Port of `src/sbom/input.ts`.

use std::cmp::Ordering;

use std::collections::VecDeque;

use indexmap::IndexMap;
use serde_json::{Map, Value};
use velella_ebb::sbom::detect::{SbomFamily, detect_sbom};
use velella_ebb::sbom::document::{
    PREDICTION_PROFILE, prediction_from_property, prediction_from_statement, records,
    spdx_has_type, spdx_package_identity,
};
use velella_ebb::sbom::index::SbomFormat;
use velella_ebb::sbom::read::SbomComponent;
use velella_ebb::validate::issues::pointer_segment;

use crate::port::check_dependency::check_dependency;
use crate::port::offing_error::node_fs_error;
use crate::port::offing_error::{PortError, PortResult, js_json_parse};
use crate::port::required::js_trim;

type CheckFn<'a> = &'a dyn Fn(&Value) -> PortResult<Value>;
type ComponentCallback<'a> = &'a mut dyn FnMut(&Value, &str, &Value, &str, &[Value]);
type MissingPurlCallback<'a> = &'a mut dyn FnMut(&str, &str);

/// Callbacks used while checking SBOM components.
#[derive(Default)]
pub struct ScanInputOptions<'a> {
    pub check: Option<CheckFn<'a>>,
    pub on_missing_purl: Option<MissingPurlCallback<'a>>,
    pub on_component: Option<ComponentCallback<'a>>,
}

/// The error a CycloneDX document cannot be parsed or checked.
pub fn cyclone_dx_error_new(message: &str) -> PortError {
    PortError::named("CycloneDxError", "invalid-sbom", message)
}

/// The error an SPDX document cannot be parsed or checked.
pub fn spdx_error_new(message: &str) -> PortError {
    PortError::named("SpdxError", "invalid-sbom", message)
}

/// ```typescript
/// object(value: unknown): value is JsonObject
/// ```
pub fn object(value: &Value) -> bool {
    value.is_object()
}

fn plain(message: impl Into<String>) -> PortError {
    PortError::plain(message)
}

fn unescape_segment(part: &str) -> String {
    part.replace("~1", "/").replace("~0", "~")
}

fn pointer_ref<'a>(input: &'a Value, pointer: &str) -> Option<&'a Value> {
    let mut value = input;
    for part in pointer.split('/').skip(1) {
        let key = unescape_segment(part);
        let next = match value {
            Value::Array(items) => key.parse::<usize>().ok().and_then(|index| items.get(index)),
            Value::Object(map) => map.get(&key),
            _ => None,
        };
        value = next?;
    }
    value.is_object().then_some(value)
}

/// ```typescript
/// atPointer(input: unknown, pointer: string): JsonObject
/// ```
pub fn at_pointer(input: &Value, pointer: &str) -> Value {
    pointer_ref(input, pointer)
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()))
}

/// ```typescript
/// validateStrings(owner: JsonObject, fields: string[], pointer: string): void
/// ```
pub fn validate_strings(owner: &Value, fields: &[&str], pointer: &str) -> PortResult<()> {
    for key in fields {
        if let Some(value) = owner.get(*key)
            && !value.is_string()
        {
            return Err(plain(format!("{pointer}/{key} must be a string.")));
        }
    }
    Ok(())
}

/// ```typescript
/// spdx2References(component: SbomComponent, owner: JsonObject): SbomComponent[]
/// ```
pub fn spdx2_references(
    component: &SbomComponent,
    owner: &Value,
) -> PortResult<Vec<SbomComponent>> {
    validate_strings(owner, &["versionInfo", "SPDXID"], &component.pointer)?;
    let refs = owner
        .get("externalRefs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut references = Vec::new();
    for (index, reference) in refs.iter().enumerate() {
        let pointer = format!("{}/externalRefs/{index}", component.pointer);
        if !reference.is_object() || !reference.get("referenceType").is_some_and(Value::is_string) {
            return Err(plain(format!("{pointer} needs a referenceType.")));
        }
        let reference_type = reference
            .get("referenceType")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if reference_type.to_lowercase() != "purl" {
            continue;
        }
        let Some(locator) = reference
            .get("referenceLocator")
            .filter(|value| value.is_string())
        else {
            return Err(plain(format!("{pointer} needs a referenceLocator.")));
        };
        let mut copy = component.clone();
        copy.purl = locator.as_str().map(str::to_owned);
        copy.purl_pointer = Some(format!("{pointer}/referenceLocator"));
        references.push(copy);
    }
    Ok(references)
}

/// ```typescript
/// validateCycloneDx(input: JsonObject): void
/// ```
pub fn validate_cyclone_dx(input: &Value) -> PortResult<()> {
    if !input.get("specVersion").is_some_and(Value::is_string) {
        return Err(plain("CycloneDX specVersion must be a string."));
    }
    let Some(metadata) = input.get("metadata") else {
        return Ok(());
    };
    if !metadata.is_object()
        || (metadata.get("component").is_some()
            && !metadata.get("component").is_some_and(Value::is_object))
    {
        return Err(plain(
            "CycloneDX metadata and metadata.component must be objects.",
        ));
    }
    Ok(())
}

fn parse_purl_version(purl: &str) -> PortResult<Option<String>> {
    let parsed = velella_ebb::purl::parse_purl(purl)
        .map_err(|error| PortError::named("PurlError", error.code.as_str(), error.message))?;
    Ok(parsed.version)
}

/// ```typescript
/// componentLocation(component: SbomComponent, format: SbomFamily): string
/// ```
pub fn component_location(component: &SbomComponent, format: SbomFamily) -> String {
    if format == SbomFamily::Spdx2 {
        return component
            .purl_pointer
            .as_deref()
            .map(|pointer| pointer.replace("/referenceLocator", ""))
            .unwrap_or_else(|| component.pointer.clone());
    }
    if !component.pointer.is_empty() {
        component.pointer.clone()
    } else if let Some(pointer) = &component.purl_pointer {
        pointer.clone()
    } else {
        "/type".into()
    }
}

fn check_component_with(
    component: &SbomComponent,
    owner: &Value,
    format: SbomFamily,
    options: &mut ScanInputOptions<'_>,
) -> PortResult<Value> {
    let purl = component.purl.clone().unwrap_or_default();
    let location = component_location(component, format);
    let check = options.check.unwrap_or(&check_dependency);
    let checked = (|| -> PortResult<Value> {
        let parsed_version = parse_purl_version(&purl)?;
        let version = parsed_version.or_else(|| component.version.clone());
        let mut input = Map::new();
        input.insert("purl".into(), Value::String(purl.clone()));
        if let Some(version) = version.filter(|version| !version.is_empty()) {
            input.insert("version".into(), Value::String(version));
        }
        check(&Value::Object(input))
    })()
    .map_err(|error| plain(format!("Cannot check {location}: {}", error.message)))?;
    let mut result = match checked {
        Value::Object(map) => map,
        _ => {
            return Err(plain(format!(
                "Cannot check {location}: invalid check result"
            )));
        }
    };
    result.insert("location".into(), Value::String(location));
    if let Some(id) = &component.id {
        let key = if format == SbomFamily::Cyclonedx {
            "bomRef"
        } else {
            "spdxId"
        };
        result.insert(key.into(), Value::String(id.clone()));
    }
    let result = Value::Object(result);
    if let Some(callback) = options.on_component.as_deref_mut() {
        callback(
            &result,
            &purl,
            owner,
            format.as_str(),
            &component.predictions,
        );
    }
    Ok(result)
}

/// ```typescript
/// checkComponent(component: SbomComponent, owner: JsonObject, format: SbomFamily, options: ScanInputOptions): Promise<SbomComponentCheck>
/// ```
pub fn check_component(
    component: &SbomComponent,
    owner: &Value,
    format: SbomFamily,
    options: &mut ScanInputOptions<'_>,
) -> PortResult<Value> {
    check_component_with(component, owner, format, options)
}

fn pointer_of(path: &[String]) -> String {
    path.iter()
        .map(|segment| format!("/{}", pointer_segment(segment)))
        .collect()
}

fn json_text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::to_owned)
}

fn cyclonedx_components(document: &Value) -> PortResult<Vec<SbomComponent>> {
    let mut queue: VecDeque<(&Value, Vec<String>)> = VecDeque::new();
    if let Some(root) = document
        .get("metadata")
        .and_then(|metadata| metadata.get("component"))
        .filter(|component| component.is_object())
    {
        queue.push_back((root, vec!["metadata".into(), "component".into()]));
    }
    for (index, node) in records(document.get("components"), "components")
        .map_err(|error| plain(error.message))?
        .into_iter()
        .enumerate()
    {
        queue.push_back((node, vec!["components".into(), index.to_string()]));
    }
    let mut found = Vec::new();
    while let Some((node, path)) = queue.pop_front() {
        let predictions = records(node.get("properties"), "properties")
            .map_err(|error| plain(error.message))?
            .into_iter()
            .filter(|property| {
                property.get("name").and_then(Value::as_str) == Some(PREDICTION_PROFILE)
            })
            .filter_map(|property| prediction_from_property(property.get("value")))
            .collect();
        let purl = json_text(node.get("purl"));
        let version = json_text(node.get("version"));
        let mut purl_path = path.clone();
        purl_path.push("purl".into());
        let mut version_path = path.clone();
        version_path.push("version".into());
        found.push(SbomComponent {
            name: json_text(node.get("name")),
            id: json_text(node.get("bom-ref")),
            pointer: pointer_of(&path),
            purl_pointer: purl.as_ref().map(|_| pointer_of(&purl_path)),
            version_pointer: version.as_ref().map(|_| pointer_of(&version_path)),
            purl,
            version,
            predictions,
        });
        for (index, next) in records(node.get("components"), "components")
            .map_err(|error| plain(error.message))?
            .into_iter()
            .enumerate()
        {
            let mut child = path.clone();
            child.push("components".into());
            child.push(index.to_string());
            queue.push_back((next, child));
        }
        if node.get("pedigree").is_some_and(Value::is_object) {
            for key in ["ancestors", "descendants", "variants"] {
                let name = format!("pedigree.{key}");
                let entries = records(
                    node.get("pedigree").and_then(|pedigree| pedigree.get(key)),
                    &name,
                )
                .map_err(|error| plain(error.message))?;
                for (index, next) in entries.into_iter().enumerate() {
                    let mut child = path.clone();
                    child.push("pedigree".into());
                    child.push(key.into());
                    child.push(index.to_string());
                    queue.push_back((next, child));
                }
            }
        }
    }
    Ok(found)
}

fn spdx_component(
    node: &Value,
    path: &[String],
    spdx3: bool,
    predictions: Vec<Value>,
) -> PortResult<SbomComponent> {
    let identity = spdx_package_identity(node, spdx3).map_err(|error| plain(error.message))?;
    let purl = json_text(identity.purl);
    let version = json_text(identity.version);
    let purl_pointer = purl.as_ref().map(|_| {
        let mut path = path.to_vec();
        path.extend(identity.purl_path.iter().cloned());
        pointer_of(&path)
    });
    let version_pointer = version.as_ref().map(|_| {
        let mut path = path.to_vec();
        path.push(identity.version_path.into());
        pointer_of(&path)
    });
    Ok(SbomComponent {
        name: json_text(node.get("name")),
        id: json_text(node.get(if spdx3 { "spdxId" } else { "SPDXID" })),
        pointer: pointer_of(path),
        purl_pointer,
        version_pointer,
        purl,
        version,
        predictions,
    })
}

fn spdx2_components(document: &Value) -> PortResult<Vec<SbomComponent>> {
    let mut components = Vec::new();
    for (index, node) in records(document.get("packages"), "packages")
        .map_err(|error| plain(error.message))?
        .into_iter()
        .enumerate()
    {
        let predictions = records(node.get("annotations"), "annotations")
            .map_err(|error| plain(error.message))?
            .into_iter()
            .filter_map(|annotation| prediction_from_statement(annotation.get("comment")))
            .collect();
        components.push(spdx_component(
            node,
            &["packages".into(), index.to_string()],
            false,
            predictions,
        )?);
    }
    Ok(components)
}

fn spdx3_components(document: &Value) -> PortResult<Vec<SbomComponent>> {
    let compact = document.get("@graph").is_none();
    let graph: Vec<&Value> = if compact {
        vec![document]
    } else {
        records(document.get("@graph"), "@graph").map_err(|error| plain(error.message))?
    };
    let mut stored: IndexMap<&str, Vec<Value>> = IndexMap::new();
    for node in &graph {
        if node.get("type").and_then(Value::as_str) != Some("Annotation") {
            continue;
        }
        if let Some(subject) = node.get("subject").and_then(Value::as_str)
            && let Some(prediction) = prediction_from_statement(node.get("statement"))
        {
            stored.entry(subject).or_default().push(prediction);
        }
    }
    let mut found = Vec::new();
    for (index, node) in graph.iter().enumerate() {
        if !spdx_has_type(node, "software_Package") {
            continue;
        }
        let predictions = node
            .get("spdxId")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .and_then(|id| stored.get(id))
            .cloned()
            .unwrap_or_default();
        let path = if compact {
            Vec::new()
        } else {
            vec!["@graph".into(), index.to_string()]
        };
        found.push(spdx_component(node, &path, true, predictions)?);
    }
    Ok(found)
}

// `velella_ebb::sbom::read::read_sbom` clones its input and drops the clone recursively, which
// overflows the stack on deeply nested SBOMs (the 1000-level nesting fixture). Keep this iterative
// reader over Ebb's document helpers until the crate exposes a borrowed reader.
fn read_components(
    input: &Value,
    format: SbomFormat,
) -> PortResult<(SbomFamily, Vec<SbomComponent>)> {
    let parsed;
    let document = match input.as_str() {
        Some(source) => {
            parsed = crate::port::offing_error::js_json_parse(source)?;
            &parsed
        }
        None => input,
    };
    if !document.is_object() {
        return Err(plain("Expected a JSON SBOM object."));
    }
    let detected = detect_sbom(document).filter(|found| {
        (format == SbomFormat::Cyclonedx) == (found.family == SbomFamily::Cyclonedx)
    });
    let Some(detected) = detected else {
        return Err(plain(
            "Expected CycloneDX 1.2–1.7 JSON, SPDX 2.3 JSON, or SPDX 3.0 JSON-LD matching the requested format.",
        ));
    };
    let components = match detected.family {
        SbomFamily::Cyclonedx => cyclonedx_components(document)?,
        SbomFamily::Spdx2 => spdx2_components(document)?,
        SbomFamily::Spdx3 => spdx3_components(document)?,
    };
    Ok((detected.family, components))
}

fn natural_compare(left: &str, right: &str) -> Ordering {
    let left_units: Vec<char> = left.chars().collect();
    let right_units: Vec<char> = right.chars().collect();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < left_units.len() && j < right_units.len() {
        if left_units[i].is_ascii_digit() && right_units[j].is_ascii_digit() {
            let start_i = i;
            let start_j = j;
            while i < left_units.len() && left_units[i].is_ascii_digit() {
                i += 1;
            }
            while j < right_units.len() && right_units[j].is_ascii_digit() {
                j += 1;
            }
            let a: String = left_units[start_i..i].iter().collect();
            let b: String = right_units[start_j..j].iter().collect();
            let a_num = a.trim_start_matches('0');
            let b_num = b.trim_start_matches('0');
            let by_length = a_num.len().cmp(&b_num.len());
            if by_length != Ordering::Equal {
                return by_length;
            }
            let by_digits = a_num.cmp(b_num);
            if by_digits != Ordering::Equal {
                return by_digits;
            }
        } else {
            let a = left_units[i].to_lowercase().collect::<String>();
            let b = right_units[j].to_lowercase().collect::<String>();
            let ord = a.cmp(&b);
            if ord != Ordering::Equal {
                return ord;
            }
            i += 1;
            j += 1;
        }
    }
    left_units.len().cmp(&right_units.len())
}

fn scan_ebb(
    input: &Value,
    options: &mut ScanInputOptions<'_>,
    expected: &str,
) -> PortResult<Vec<Value>> {
    let format_label = if expected == "cyclonedx" {
        "CycloneDX"
    } else {
        "SPDX"
    };
    let result = (|| -> PortResult<Vec<Value>> {
        if !input.is_object() {
            return Err(plain("Expected a JSON object."));
        }
        if expected == "cyclonedx" {
            validate_cyclone_dx(input)?;
        }
        let read_format = if expected == "cyclonedx" {
            SbomFormat::Cyclonedx
        } else {
            SbomFormat::Spdx
        };
        let (format, components) = read_components(input, read_format)?;
        let mut ordered = components;
        if format == SbomFamily::Cyclonedx {
            ordered.sort_by(|left, right| natural_compare(&left.pointer, &right.pointer));
        }
        let mut results = Vec::new();
        let empty = Value::Object(Map::new());
        for component in &ordered {
            let owner = pointer_ref(input, &component.pointer).unwrap_or(&empty);
            if format == SbomFamily::Cyclonedx {
                validate_strings(owner, &["purl", "version", "bom-ref"], &component.pointer)?;
            }
            let references = if format == SbomFamily::Spdx2 {
                spdx2_references(component, owner)?
            } else {
                vec![component.clone()]
            };
            let mut usable = Vec::new();
            for reference in references {
                let Some(purl) = reference.purl.as_deref() else {
                    continue;
                };
                if purl.is_empty() && options.on_missing_purl.is_some() {
                    continue;
                }
                usable.push(reference);
            }
            if usable.is_empty() {
                let pointer = component_location(component, format);
                let name = missing_purl_name(component.name.as_deref(), &pointer);
                if let Some(callback) = options.on_missing_purl.as_deref_mut() {
                    callback(&name, &pointer);
                }
            }
            for reference in &usable {
                results.push(check_component_with(reference, owner, format, options)?);
            }
        }
        Ok(results)
    })();
    match result {
        Ok(results) => Ok(results),
        Err(error) => {
            let article = if expected == "cyclonedx" { "a" } else { "an" };
            let message = format!("Expected {article} {format_label} SBOM: {}", error.message);
            Err(if expected == "cyclonedx" {
                cyclone_dx_error_new(&message)
            } else {
                spdx_error_new(&message)
            })
        }
    }
}

/// ```typescript
/// scanEbb(input: unknown, options: ScanInputOptions, expected: "cyclonedx" | "spdx")
/// ```
pub fn scan_ebb_with(
    input: &Value,
    options: &mut ScanInputOptions<'_>,
    expected: &str,
) -> PortResult<Vec<Value>> {
    scan_ebb(input, options, expected)
}

/// ```typescript
/// scanCycloneDx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_cyclone_dx(input: &Value) -> PortResult<Vec<Value>> {
    let mut options = ScanInputOptions::default();
    scan_ebb(input, &mut options, "cyclonedx")
}

/// ```typescript
/// scanSpdx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_spdx(input: &Value) -> PortResult<Vec<Value>> {
    let mut options = ScanInputOptions::default();
    scan_ebb(input, &mut options, "spdx")
}

fn read_file_input(path: &str, format: &str) -> PortResult<Value> {
    let error_type = if format == "CycloneDX BOM" {
        cyclone_dx_error_new
    } else {
        spdx_error_new
    };
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            let message = node_fs_error(&error, "open", path).message;
            return Err(error_type(&format!(
                "Cannot read {format} {path}: {message}"
            )));
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    match js_json_parse(&text) {
        Ok(value) => Ok(value),
        Err(error) => Err(error_type(&format!(
            "Cannot read {format} {path}: {}",
            error.message
        ))),
    }
}

/// ```typescript
/// scanCycloneDxFile(path: string): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_cyclone_dx_file(path: &str) -> PortResult<Vec<Value>> {
    let input = read_file_input(path, "CycloneDX BOM")?;
    scan_cyclone_dx(&input)
}

/// ```typescript
/// scanSpdxFile(path: string): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_spdx_file(path: &str) -> PortResult<Vec<Value>> {
    let input = read_file_input(path, "SPDX document")?;
    scan_spdx(&input)
}

fn invalid_sbom(message: impl Into<String>) -> PortError {
    PortError::offing("invalid-sbom", message)
}

fn missing_purl_name(name: Option<&str>, pointer: &str) -> String {
    match name {
        Some(name) if !js_trim(name).is_empty() => name.to_owned(),
        _ => pointer.to_owned(),
    }
}

fn scan_syft(artifacts: &Value, options: &mut ScanInputOptions<'_>) -> PortResult<Vec<Value>> {
    let Value::Array(artifacts) = artifacts else {
        return Err(invalid_sbom("Syft artifacts must be an array."));
    };
    let mut results = Vec::new();
    for (index, value) in artifacts.iter().enumerate() {
        let location = format!("/artifacts/{index}");
        if !value.is_object() {
            return Err(invalid_sbom(format!("Syft {location} must be an object.")));
        }
        let purl = value.get("purl");
        if purl.is_none() || purl.is_some_and(|value| value.as_str() == Some("")) {
            let raw_name = value.get("name").and_then(Value::as_str);
            let name = missing_purl_name(Some(raw_name.unwrap_or(&location)), &location);
            if let Some(callback) = options.on_missing_purl.as_deref_mut() {
                callback(&name, &location);
            }
            continue;
        }
        let version = value.get("version");
        let bad_purl = !purl.is_some_and(Value::is_string);
        let bad_version = version.is_some_and(|version| !version.is_string());
        if bad_purl || bad_version {
            return Err(invalid_sbom(format!(
                "Syft {location} purl and version must be strings."
            )));
        }
        let purl = purl.and_then(Value::as_str).unwrap_or_default();
        let version = version.and_then(Value::as_str);
        let check = options.check.unwrap_or(&check_dependency);
        let checked = (|| -> PortResult<Value> {
            let parsed_version = parse_purl_version(purl)?;
            let version = parsed_version
                .or_else(|| version.map(str::to_owned))
                .filter(|version| !version.is_empty());
            let mut input = Map::new();
            input.insert("purl".into(), Value::String(purl.to_owned()));
            if let Some(version) = version {
                input.insert("version".into(), Value::String(version));
            }
            check(&Value::Object(input))
        })()
        .map_err(|error| {
            invalid_sbom(format!("Cannot check Syft {location}: {}", error.message))
        })?;
        let mut result = match checked {
            Value::Object(map) => map,
            _ => {
                return Err(invalid_sbom(format!(
                    "Cannot check Syft {location}: invalid check result"
                )));
            }
        };
        result.insert("location".into(), Value::String(location));
        results.push(Value::Object(result));
    }
    Ok(results)
}

/// ```typescript
/// scanSbomInput(input: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]>
/// ```
pub fn scan_sbom_input(
    input: &Value,
    options: &mut ScanInputOptions<'_>,
) -> PortResult<Vec<Value>> {
    if input.is_object() {
        if input.get("bomFormat").and_then(Value::as_str) == Some("CycloneDX") {
            return scan_ebb(input, options, "cyclonedx");
        }
        if input.get("spdxVersion").is_some_and(Value::is_string) || input.get("@context").is_some()
        {
            return scan_ebb(input, options, "spdx");
        }
        if input
            .get("descriptor")
            .filter(|descriptor| descriptor.is_object())
            .and_then(|descriptor| descriptor.get("name"))
            .and_then(Value::as_str)
            == Some("syft")
        {
            return scan_syft(input.get("artifacts").unwrap_or(&Value::Null), options);
        }
    }
    Err(invalid_sbom(
        "Expected a CycloneDX, SPDX 2.3/3.0 or Syft JSON SBOM.",
    ))
}
