//! Package-local adapters for the Wave 2 Specialized Detectors package.
//!
//! Source Usage (`src/source-usage.ts` and the Dart/Swift dynamic reference scanners in
//! `src/usage/dynamic-references.ts`) is wired through `DefaultSpecialUsage`; the boundary stays
//! injectable for recordings and tests.

use crate::port::required::{CoreResult, JsError};
use crate::types::{
    DetectorUnclassifiedReference, SourceLocation, SourceUsageAnalysis, SourceUsageContract,
};
use serde_json::Value;

/// The characters JavaScript's `\s` and `trim` treat as whitespace (unlike Rust, it excludes
/// U+0085 and includes U+FEFF).
pub const JS_SPACE_INNER: &str = r"\x{0009}-\x{000D} \x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";
pub const JS_SPACE_CLASS: &str = r"[\x{0009}-\x{000D} \x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";

pub fn is_js_space(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000D}'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

pub fn js_trim_start(text: &str) -> &str {
    text.trim_start_matches(is_js_space)
}

pub fn js_trim_end(text: &str) -> &str {
    text.trim_end_matches(is_js_space)
}

/// Replaces regex `\s` with JavaScript's whitespace class.
pub fn js_space_pattern(pattern: &str) -> String {
    pattern.replace(r"\s", JS_SPACE_CLASS)
}

/// JavaScript's `contents.split(/\r?\n/)`: only a CR before LF is removed, never a trailing lone CR.
pub fn split_crlf_lines(contents: &str) -> Vec<String> {
    let chars: Vec<char> = contents.chars().collect();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (index, character) in chars.iter().enumerate() {
        if *character == '\n' {
            let end = if index > start && chars[index - 1] == '\r' {
                index - 1
            } else {
                index
            };
            lines.push(chars[start..end].iter().collect());
            start = index + 1;
        }
    }
    lines.push(chars[start..].iter().collect());
    lines
}

pub trait SpecialUsageBoundary {
    fn analyze(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>>;

    fn find_dart_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>>;

    fn find_swift_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>>;
}

fn dynamic_reference_values<T: serde::Serialize>(references: Vec<T>) -> CoreResult<Vec<Value>> {
    references
        .into_iter()
        .map(|reference| {
            serde_json::to_value(reference).map_err(|error| JsError::error(error.to_string()))
        })
        .collect()
}

/// Production Source Usage wiring for the Dart and Swift detectors.
pub struct DefaultSpecialUsage;

impl SpecialUsageBoundary for DefaultSpecialUsage {
    fn analyze(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>> {
        crate::port::source_usage::analyze_source_usage(root, contracts, options)
    }

    fn find_dart_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        let references =
            crate::port::usage::dynamic_references::find_dart_dynamic_references(root, None)?;
        dynamic_reference_values(references)
    }

    fn find_swift_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        let references =
            crate::port::usage::dynamic_references::find_swift_dynamic_references(root, None)?;
        dynamic_reference_values(references)
    }
}

pub fn unclassified_reference(component: &str, reference: &Value) -> DetectorUnclassifiedReference {
    let path = reference.get("path").and_then(Value::as_str).unwrap_or("");
    let line = reference.get("line").and_then(Value::as_f64);
    let column = reference.get("column").and_then(Value::as_f64);
    DetectorUnclassifiedReference {
        component: component.to_owned(),
        reference: reference
            .get("reference")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        reason: reference
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line,
            column,
            json_pointer: None,
        },
    }
}
