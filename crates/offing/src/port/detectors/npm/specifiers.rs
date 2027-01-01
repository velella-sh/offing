//! Port of `src/detectors/npm/specifiers.ts`.

use crate::port::detectors::package_support::{DeferredMasking, MaskingBoundary};
use crate::port::required::{CoreResult, JsError};
use crate::types::SourceLanguage;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub struct ImportSpecifier {
    pub registry: String,
    pub name: String,
    pub range: String,
    pub subpath: String,
    pub text: String,
    pub line: f64,
    pub column: f64,
    pub start: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComputedSpecifier {
    pub text: String,
    pub line: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportSpecifiers {
    pub literal: Vec<ImportSpecifier>,
    pub computed: Vec<ComputedSpecifier>,
}

static IMPORT: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r#"((?<![A-Za-z0-9_])(?:from|import|require)(?![A-Za-z0-9_])\s*\(?\s*)(["'`])((?:npm|jsr):[^"'`]*)\2(\s*\+)?"#,
    )
    .expect("import pattern")
});
static SPECIFIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(npm|jsr):/?((?:@[^/@\s]+/)?[^/@\s]+)(?:@([^/]+))?(/.*)?$")
        .expect("specifier pattern")
});

fn utf16_units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

pub fn import_specifiers_with(
    source: &str,
    language: SourceLanguage,
    masking: &dyn MaskingBoundary,
) -> CoreResult<ImportSpecifiers> {
    let mut found = ImportSpecifiers::default();
    let mut state = serde_json::json!({"blockComment": false});
    let mut offset = 0usize;
    for (index, raw) in source.split('\n').enumerate() {
        let masked = masking.mask_code_line(raw, language, &mut state)?;
        let raw_units = utf16_units(raw);
        let masked_units = utf16_units(&masked);
        let mut captures_iter = IMPORT.captures_iter(raw);
        while let Some(Ok(captures)) = captures_iter.next() {
            let whole = captures
                .get(0)
                .ok_or_else(|| JsError::error("missing import match"))?;
            let start_byte = whole.start();
            let match_index = raw[..start_byte].encode_utf16().count();
            let raw_unit = raw_units.get(match_index).copied();
            let masked_unit = masked_units.get(match_index).copied();
            if masked_unit != raw_unit {
                continue;
            }
            let lead = captures.get(1).map(|m| m.as_str()).unwrap_or("");
            let quote = captures.get(2).map(|m| m.as_str()).unwrap_or("");
            let text = captures.get(3).map(|m| m.as_str()).unwrap_or("");
            let concatenated = captures.get(4).is_some();
            let line = (index + 1) as f64;
            if concatenated || (quote == "`" && text.contains("${")) {
                found.computed.push(ComputedSpecifier {
                    text: text.to_owned(),
                    line,
                });
                continue;
            }
            let Some(parsed) = SPECIFIER.captures(text) else {
                continue;
            };
            let registry = parsed.get(1).map(|m| m.as_str()).unwrap_or("");
            if registry != "npm" && registry != "jsr" {
                continue;
            }
            let Some(name) = parsed.get(2).map(|m| m.as_str()) else {
                continue;
            };
            let range = parsed.get(3).map(|m| m.as_str()).unwrap_or("");
            let subpath = parsed.get(4).map(|m| m.as_str()).unwrap_or("");
            let lead_len = lead.encode_utf16().count();
            let quote_len = quote.encode_utf16().count();
            let column = match_index + lead_len + quote_len + 1;
            let start = offset + column - 1;
            found.literal.push(ImportSpecifier {
                registry: registry.to_owned(),
                name: name.to_owned(),
                range: range.to_owned(),
                subpath: subpath.to_owned(),
                text: text.to_owned(),
                line,
                column: column as f64,
                start: start as f64,
            });
        }
        offset += raw.encode_utf16().count() + 1;
    }
    Ok(found)
}

pub fn import_specifiers(source: &str, language: SourceLanguage) -> CoreResult<ImportSpecifiers> {
    import_specifiers_with(source, language, &DeferredMasking)
}

pub fn import_specifiers_to_value(specifiers: &ImportSpecifiers) -> Value {
    serde_json::json!({
        "literal": specifiers.literal.iter().map(|specifier| serde_json::json!({
            "registry": specifier.registry,
            "name": specifier.name,
            "range": specifier.range,
            "subpath": specifier.subpath,
            "text": specifier.text,
            "line": specifier.line,
            "column": specifier.column,
            "start": specifier.start,
        })).collect::<Vec<_>>(),
        "computed": specifiers.computed.iter().map(|specifier| serde_json::json!({
            "text": specifier.text,
            "line": specifier.line,
        })).collect::<Vec<_>>(),
    })
}
