//! Package-local adapters shared by the Wave 2 package detectors.
//!
//! The deferred Source Usage imports (`src/source-usage.ts`, `src/usage/masking.ts`,
//! `src/usage/python.ts`) stay injectable here until the owning Wave 2 packages wire them.

use crate::port::collation::locale_compare;
pub use crate::port::required::js_number;
use crate::port::required::{CoreResult, JsError};
use crate::types::{
    DetectorUnclassifiedReference, MigrationImpact, MigrationImpactLevel, SourceLanguage,
    SourceLocation, SourceUsage, SourceUsageAnalysis, SourceUsageContract,
};
use serde_json::{Map, Value, json};
use std::path::Path;

pub fn locale_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    locale_compare(left, right)
}

pub fn js_dirname(path: &str) -> String {
    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
        _ => ".".to_owned(),
    }
}

pub fn resolve_path(root: &str, parts: &[&str]) -> String {
    let mut path = Path::new(root).to_path_buf();
    for part in parts {
        if !part.is_empty() {
            path.push(part);
        }
    }
    path.to_string_lossy().into_owned()
}

pub fn impact_for(usages: &[SourceUsage]) -> MigrationImpact {
    let usage_count = usages.len() as f64;
    let mut paths = std::collections::HashSet::new();
    for usage in usages {
        paths.insert(usage.location.path.clone());
    }
    let level = if usage_count == 0.0 {
        MigrationImpactLevel::None
    } else if usage_count <= 3.0 {
        MigrationImpactLevel::Low
    } else if usage_count <= 10.0 {
        MigrationImpactLevel::Medium
    } else {
        MigrationImpactLevel::High
    };
    MigrationImpact {
        usage_count,
        affected_files: paths.len() as f64,
        level,
    }
}

pub fn usage_at(
    path: &str,
    line: f64,
    kind: &str,
    language: SourceLanguage,
    symbol: &str,
    excerpt: &str,
) -> SourceUsage {
    SourceUsage {
        kind: serde_json::from_value(Value::String(kind.to_owned()))
            .unwrap_or(crate::types::SourceUsageKind::Import),
        language,
        symbol: symbol.to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(line),
            column: None,
            json_pointer: None,
        },
        excerpt: excerpt.to_owned(),
    }
}

pub fn unclassified(
    component: &str,
    reference: &str,
    reason: &str,
    path: &str,
    line: f64,
) -> DetectorUnclassifiedReference {
    DetectorUnclassifiedReference {
        component: component.to_owned(),
        reference: reference.to_owned(),
        reason: reason.to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(line),
            column: None,
            json_pointer: None,
        },
    }
}

pub fn no_version_data_reference(
    path: &str,
    line: f64,
    component: &str,
    reference: &str,
) -> DetectorUnclassifiedReference {
    unclassified(
        component,
        reference,
        "no-data: this version declaration cannot be resolved offline",
        path,
        line,
    )
}

/// `miseDeclarations` with the TypeScript callback parser. `parse` returns `None` for a PURL the
/// detector does not read, and an empty list when the pin is read but cannot be judged.
pub fn mise_declarations_with<F>(
    path: &str,
    contents: &str,
    parse: F,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Value>>
where
    F: Fn(&str, &str, f64) -> Option<Vec<Value>>,
{
    let mut declarations = Vec::new();
    for pin in crate::port::version_files::mise::parse_mise_pins(contents)? {
        let purl = pin.get("purl").and_then(Value::as_str).unwrap_or("");
        let value = pin.get("value").and_then(Value::as_str).unwrap_or("");
        let line = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let Some(parsed) = parse(purl, value, line) else {
            continue;
        };
        if parsed.is_empty() {
            unclassified.push(crate::port::version_files::mise::no_version_data(
                path, line, purl, value,
            )?);
        }
        declarations.extend(parsed);
    }
    Ok(declarations)
}

pub fn deferred_error(what: &str) -> JsError {
    JsError::error(format!(
        "{what} boundary is deferred until the Wave 2 Source Usage integration"
    ))
}

/// The deferred Source Usage analyzer and dynamic-reference scanner.
pub trait SourceUsageBoundary {
    fn analyze(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>>;

    fn analyze_with_skips(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<(Vec<SourceUsageAnalysis>, Vec<String>)> {
        Ok((self.analyze(root, contracts, options)?, Vec::new()))
    }

    fn find_php_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        let _ = root;
        Err(deferred_error("php dynamic references"))
    }

    fn analyze_python_file(
        &self,
        file: &Value,
        contracts: &[SourceUsageContract],
    ) -> CoreResult<Option<Value>> {
        let _ = (file, contracts);
        Err(deferred_error("python file analysis"))
    }
}

/// Production entry point until the Source Usage package is wired in.
pub struct DeferredSourceUsage;

impl SourceUsageBoundary for DeferredSourceUsage {
    fn analyze(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>> {
        crate::port::source_usage::analyze_source_usage(root, contracts, options)
            .map_err(|error| JsError::error(error.to_string()))
    }

    fn find_php_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        crate::port::usage::dynamic_references::find_php_dynamic_references(root, None)
            .map_err(|error| JsError::error(error.to_string()))
    }

    fn analyze_python_file(
        &self,
        file: &Value,
        contracts: &[SourceUsageContract],
    ) -> CoreResult<Option<Value>> {
        crate::port::usage::python::analyze_python_file(file, contracts)
            .map_err(|error| JsError::error(error.to_string()))
    }
}

/// The deferred `maskCodeLine` seam used by `npm/specifiers.ts`.
pub trait MaskingBoundary {
    fn mask_code_line(
        &self,
        line: &str,
        language: SourceLanguage,
        state: &mut Value,
    ) -> CoreResult<String>;
}

pub struct DeferredMasking;

impl MaskingBoundary for DeferredMasking {
    fn mask_code_line(
        &self,
        line: &str,
        language: SourceLanguage,
        state: &mut Value,
    ) -> CoreResult<String> {
        let _ = (line, language, state);
        Err(deferred_error("usage masking"))
    }
}

/// Replays a fixed line -> masked text table for module recordings.
pub struct RecordedMasking {
    pub lines: Map<String, Value>,
    pub by_language: Map<String, Value>,
}

impl RecordedMasking {
    pub fn from_value(value: &Value) -> Self {
        Self {
            lines: value
                .get("maskedLines")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            by_language: value
                .get("maskedByLanguage")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
        }
    }
}

impl MaskingBoundary for RecordedMasking {
    fn mask_code_line(
        &self,
        line: &str,
        language: SourceLanguage,
        state: &mut Value,
    ) -> CoreResult<String> {
        let _ = state;
        let language_key = language.as_str();
        let table = self
            .by_language
            .get(language_key)
            .and_then(Value::as_object)
            .unwrap_or(&self.lines);
        if let Some(Value::String(masked)) = table.get(line) {
            return Ok(masked.clone());
        }
        if table.is_empty() {
            return Ok(line.to_owned());
        }
        Err(JsError::error("recorded masked line is missing"))
    }
}

fn hex4(bytes: &[u8]) -> Option<u16> {
    if bytes.len() < 4 {
        return None;
    }
    let mut value = 0u16;
    for byte in &bytes[..4] {
        let digit = char::from(*byte).to_digit(16)? as u16;
        value = value * 16 + digit;
    }
    Some(value)
}

pub fn replace_lone_surrogates(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut index = 0;
    let mut in_string = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'"' {
            in_string = !in_string;
            out.push('"');
            index += 1;
            continue;
        }
        if in_string && byte == b'\\' {
            if let Some(&next) = bytes.get(index + 1) {
                if next == b'u'
                    && index + 6 <= bytes.len()
                    && let Some(unit) = hex4(&bytes[index + 2..index + 6])
                {
                    if (0xD800..=0xDBFF).contains(&unit) {
                        if index + 12 <= bytes.len()
                            && bytes[index + 6] == b'\\'
                            && bytes[index + 7] == b'u'
                            && let Some(low) = hex4(&bytes[index + 8..index + 12])
                            && (0xDC00..=0xDFFF).contains(&low)
                        {
                            out.push_str(&text[index..index + 12]);
                            index += 12;
                            continue;
                        }
                        out.push_str("\\ufffd");
                        index += 6;
                        continue;
                    }
                    if (0xDC00..=0xDFFF).contains(&unit) {
                        out.push_str("\\ufffd");
                        index += 6;
                        continue;
                    }
                    out.push_str(&text[index..index + 6]);
                    index += 6;
                    continue;
                }
                out.push('\\');
                if next < 0x80 {
                    out.push(char::from(next));
                    index += 2;
                } else {
                    index += 1;
                }
                continue;
            }
            out.push('\\');
            index += 1;
            continue;
        }
        let Some(character) = text[index..].chars().next() else {
            break;
        };
        out.push(character);
        index += character.len_utf8();
    }
    out
}

pub fn js_array_index(key: &str) -> Option<u32> {
    let canonical = key == "0"
        || (key.starts_with(|character: char| ('1'..='9').contains(&character))
            && key.bytes().all(|byte| byte.is_ascii_digit()));
    if !canonical {
        return None;
    }
    key.parse::<u64>()
        .ok()
        .filter(|index| *index < u64::from(u32::MAX))
        .map(|index| index as u32)
}

pub fn js_ordered_keys(map: &Map<String, Value>) -> Vec<String> {
    let mut indexed: Vec<(u32, String)> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    for key in map.keys() {
        match js_array_index(key) {
            Some(index) => indexed.push((index, key.clone())),
            None => others.push(key.clone()),
        }
    }
    indexed.sort_by_key(|(index, _)| *index);
    indexed
        .into_iter()
        .map(|(_, key)| key)
        .chain(others)
        .collect()
}

pub fn value_map(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

pub fn number_value(number: f64) -> Value {
    if number.is_finite() && number.fract() == 0.0 {
        if number >= 0.0 && number <= u64::MAX as f64 {
            return Value::from(number as u64);
        }
        if number >= i64::MIN as f64 && number <= i64::MAX as f64 {
            return Value::from(number as i64);
        }
    }
    serde_json::Number::from_f64(number)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

pub fn json_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|value| value != 0.0),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

pub fn optional_truthy<T: serde::de::DeserializeOwned>(
    object: &Value,
    key: &str,
) -> CoreResult<Option<T>> {
    let Some(value) = object.get(key) else {
        return Ok(None);
    };
    if !json_truthy(Some(value)) {
        return Ok(None);
    }
    serde_json::from_value(value.clone())
        .map(Some)
        .map_err(|error| JsError::error(error.to_string()))
}

pub fn empty_analysis() -> crate::types::DetectorAnalysis {
    crate::types::DetectorAnalysis {
        findings: Vec::new(),
        unclassified: Vec::new(),
    }
}

pub fn analysis_value() -> Value {
    json!({"findings": [], "unclassified": []})
}
