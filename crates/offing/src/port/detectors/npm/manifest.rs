//! Port of `src/detectors/npm/manifest.ts`.

use crate::port::detectors::npm::lockfiles::shared::js_string_units;
use crate::port::detectors::package_support::{js_ordered_keys, replace_lone_surrogates};
use crate::port::required::{CoreResult, JsError};
use regex::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

const DEPENDENCY_SECTIONS: [&str; 3] = ["dependencies", "devDependencies", "optionalDependencies"];

static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"("(?:[^"\\]|\\[^\r\n\u{2028}\u{2029}])*")(\s*:)?|[{}]|\[|\]"#)
        .expect("valid package.json token regex")
});

fn object_from(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

/// ```typescript
/// parsePackageManifest(contents: string): PackageManifest
/// ```
pub fn parse_package_manifest(contents: &str) -> CoreResult<Value> {
    let normalized = replace_lone_surrogates(contents);
    let parsed: Value = serde_json::from_str(&normalized)
        .map_err(|error| JsError::syntax_error(error.to_string()))?;
    if !parsed.is_object() {
        return Err(JsError::syntax_error(
            "package.json must contain a JSON object",
        ));
    }
    Ok(parsed)
}

/// ```typescript
/// declaredDependencies(manifest: PackageManifest): Map<string, { range: string; section: string }>
/// ```
///
/// The JSON map keys are package names, preserving the TypeScript Map's insertion order.
pub fn declared_dependencies(manifest: &Value) -> CoreResult<Value> {
    let mut declared = Map::new();
    for section in DEPENDENCY_SECTIONS {
        let Some(section_value) = manifest.get(section) else {
            continue;
        };
        let entries: Vec<(String, Value)> = match section_value {
            Value::Null => Vec::new(),
            Value::Object(map) => js_ordered_keys(map)
                .into_iter()
                .filter_map(|name| map.get(&name).map(|range| (name, range.clone())))
                .collect(),
            Value::Array(items) => items
                .iter()
                .enumerate()
                .map(|(index, range)| (index.to_string(), range.clone()))
                .collect(),
            Value::String(text) => js_string_units(text)
                .into_iter()
                .enumerate()
                .map(|(index, character)| (index.to_string(), Value::String(character)))
                .collect(),
            _ => Vec::new(),
        };
        for (name, range) in entries {
            declared.insert(
                name,
                object_from(vec![
                    ("range", range),
                    ("section", Value::String(section.to_owned())),
                ]),
            );
        }
    }
    Ok(Value::Object(declared))
}

fn byte_index_at_utf16(text: &str, units: usize) -> usize {
    let mut seen = 0usize;
    for (byte, character) in text.char_indices() {
        if seen >= units {
            return byte;
        }
        let width = character.len_utf16();
        if seen + width > units {
            return byte;
        }
        seen += width;
    }
    text.len()
}

/// ```typescript
/// declarationLine(contents: string, section: string, name: string): number
/// ```
pub fn declaration_line(contents: &str, section: &str, name: &str) -> CoreResult<f64> {
    let Some(offset) = declaration_offset(contents, section, name)? else {
        return Ok(1.0);
    };
    let units = if offset.is_finite() && offset > 0.0 {
        offset as usize
    } else {
        0
    };
    let end = byte_index_at_utf16(contents, units);
    let line = contents.as_bytes()[..end]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1;
    Ok(line as f64)
}

/// ```typescript
/// declarationOffset(contents: string, section: string, name: string): number | undefined
/// ```
pub fn declaration_offset(contents: &str, section: &str, name: &str) -> CoreResult<Option<f64>> {
    let mut depth = 0i64;
    let mut top_key = String::new();
    let mut found: Option<usize> = None;
    for captures in TOKEN.captures_iter(contents) {
        let Some(whole) = captures.get(0) else {
            continue;
        };
        let text = whole.as_str();
        if text == "{" || text == "[" {
            depth += 1;
        } else if text == "}" || text == "]" {
            depth -= 1;
        } else if captures.get(2).is_some() {
            let key_json = captures
                .get(1)
                .map(|capture| capture.as_str())
                .unwrap_or("");
            let normalized_key = replace_lone_surrogates(key_json);
            let key: String = serde_json::from_str(&normalized_key)
                .map_err(|error| JsError::syntax_error(error.to_string()))?;
            if depth == 1 {
                top_key = key;
            } else if depth == 2 && top_key == section && key == name {
                found = Some(contents[..whole.start()].encode_utf16().count());
            }
        }
    }
    Ok(found.map(|offset| offset as f64))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_only_json_objects() {
        assert_eq!(
            parse_package_manifest("{\"name\":\"x\"}").unwrap(),
            json!({"name": "x"})
        );
        for contents in ["[]", "null", "1", "\"x\"", "true"] {
            let error = parse_package_manifest(contents).unwrap_err();
            assert_eq!(error.name, "SyntaxError");
            assert_eq!(error.message, "package.json must contain a JSON object");
        }
        let error = parse_package_manifest("{").unwrap_err();
        assert_eq!(error.name, "SyntaxError");
    }

    #[test]
    fn declared_dependencies_merges_sections_with_last_winning() {
        let manifest = parse_package_manifest(
            r#"{
              "dependencies": {"a": "1", "b": "1"},
              "devDependencies": {"b": "2", "c": "2"},
              "optionalDependencies": {"a": "3"},
              "peerDependencies": {"d": "4"}
            }"#,
        )
        .unwrap();
        assert_eq!(
            declared_dependencies(&manifest).unwrap(),
            json!({
                "a": {"range": "3", "section": "optionalDependencies"},
                "b": {"range": "2", "section": "devDependencies"},
                "c": {"range": "2", "section": "devDependencies"}
            })
        );
    }

    #[test]
    fn finds_declaration_line_and_offset() {
        let contents = "{\n  \"engines\": {\n    \"node\": \">=18\"\n  },\n  \"overrides\": {\n    \"engines\": { \"node\": \"16\" }\n  }\n}\n";
        assert_eq!(declaration_line(contents, "engines", "node").unwrap(), 3.0);
        let offset = declaration_offset(contents, "engines", "node")
            .unwrap()
            .unwrap();
        assert_eq!(&contents[offset as usize..offset as usize + 6], "\"node\"");
        assert_eq!(declaration_line(contents, "volta", "node").unwrap(), 1.0);
    }

    #[test]
    fn last_duplicate_key_wins_and_offsets_are_utf16() {
        let contents = "{\n\"x\": \"é\",\n\"engines\": {\n\"node\": \"18\", \"node\": \"20\"\n}\n}";
        let offset = declaration_offset(contents, "engines", "node")
            .unwrap()
            .unwrap();
        assert_eq!(declaration_line(contents, "engines", "node").unwrap(), 4.0);
        let expected = contents[..contents.find("\"node\": \"20\"").unwrap()]
            .encode_utf16()
            .count();
        assert_eq!(offset as usize, expected);
    }
}
