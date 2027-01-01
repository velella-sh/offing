//! Port of `src/detectors/cpp/parse-vcpkg.ts`.

use crate::port::detectors::json_lines::{JsonNode, member, read_json_lines};
use crate::port::required::{CoreResult, js_trim};
use serde_json::{Map, Value, json};

pub use crate::port::detectors::json_lines::MAXIMUM_INPUT_BYTES;

fn object_from(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

fn line_of(node: &Value) -> Value {
    node.get("line").cloned().unwrap_or_else(|| Value::from(0))
}

fn string_of(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

/// ```typescript
/// nonEmptyString(node: JsonNode | undefined): { value: string; line: number } | undefined
/// ```
pub fn non_empty_string(node: Option<&Value>) -> CoreResult<Option<Value>> {
    let Some(node) = node else {
        return Ok(None);
    };
    if node.get("kind").and_then(Value::as_str) != Some("string") {
        return Ok(None);
    }
    let value = js_trim(string_of(node, "value").as_str()).to_owned();
    if value.is_empty() {
        return Ok(None);
    }
    Ok(Some(object_from(vec![
        ("value", Value::String(value)),
        ("line", line_of(node)),
    ])))
}

/// ```typescript
/// dependency(node: JsonNode): VcpkgDependencyDeclaration | undefined
/// ```
pub fn dependency(node: &Value) -> CoreResult<Option<Value>> {
    match node.get("kind").and_then(Value::as_str) {
        Some("string") => {
            let name = js_trim(string_of(node, "value").as_str()).to_owned();
            if name.is_empty() {
                return Ok(None);
            }
            Ok(Some(object_from(vec![
                ("kind", json!("vcpkg-dependency")),
                ("name", Value::String(name)),
                ("line", line_of(node)),
            ])))
        }
        Some("object") => {
            let name_member = member(Some(node), "name")?;
            let name_node = name_member.as_ref().and_then(|entry| entry.get("value"));
            let Some(name_info) = non_empty_string(name_node)? else {
                return Ok(None);
            };
            let name = string_of(&name_info, "value");
            let name_line = line_of(&name_info);
            let version_member = member(Some(node), "version>=")?;
            let Some(version_member) = version_member else {
                return Ok(Some(object_from(vec![
                    ("kind", json!("vcpkg-dependency")),
                    ("name", Value::String(name)),
                    ("line", name_line),
                ])));
            };
            let Some(version_node) = version_member.get("value") else {
                return Ok(Some(object_from(vec![
                    ("kind", json!("vcpkg-dependency")),
                    ("name", Value::String(name)),
                    ("line", name_line),
                ])));
            };
            let Some(constraint) = non_empty_string(Some(version_node))? else {
                return Ok(None);
            };
            Ok(Some(object_from(vec![
                ("kind", json!("vcpkg-dependency")),
                ("name", Value::String(name)),
                ("value", Value::String(string_of(&constraint, "value"))),
                ("line", line_of(&constraint)),
            ])))
        }
        _ => Ok(None),
    }
}

/// ```typescript
/// parseVcpkgJson(contents: string): VcpkgDeclaration[]
/// ```
pub fn parse_vcpkg_json(contents: &str) -> CoreResult<Vec<Value>> {
    let root: Option<JsonNode> = read_json_lines(contents, &json!({ "comments": false }))?;
    let Some(root) = root else {
        return Ok(Vec::new());
    };
    if root.get("kind").and_then(Value::as_str) != Some("object") {
        return Ok(Vec::new());
    }

    let mut declarations = Vec::new();
    let baseline =
        member(Some(&root), "builtin-baseline")?.and_then(|entry| entry.get("value").cloned());
    if let Some(baseline) = baseline.as_ref()
        && let Some(info) = non_empty_string(Some(baseline))?
    {
        declarations.push(object_from(vec![
            ("kind", json!("vcpkg-baseline")),
            ("value", Value::String(string_of(&info, "value"))),
            ("line", line_of(&info)),
        ]));
    }

    let dependencies =
        member(Some(&root), "dependencies")?.and_then(|entry| entry.get("value").cloned());
    let Some(dependencies) = dependencies else {
        return Ok(declarations);
    };
    if dependencies.get("kind").and_then(Value::as_str) != Some("array") {
        return Ok(declarations);
    }
    let Some(items) = dependencies.get("items").and_then(Value::as_array) else {
        return Ok(declarations);
    };
    for item in items {
        if let Some(declaration) = dependency(item)? {
            declarations.push(declaration);
        }
    }
    Ok(declarations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_baseline_and_dependencies_with_lines() {
        let contents = include_str!("../../../../../../tests/fixtures/cpp/positive/vcpkg.json");
        assert_eq!(
            parse_vcpkg_json(contents).unwrap(),
            vec![
                json!({"kind": "vcpkg-baseline", "value": "664933b8d385dfc01f4e0cdff4c7c74e71f6a740", "line": 5}),
                json!({"kind": "vcpkg-dependency", "name": "fmt", "line": 7}),
                json!({"kind": "vcpkg-dependency", "name": "zlib", "value": "1.2.13", "line": 10}),
                json!({"kind": "vcpkg-dependency", "name": "openssl", "line": 13}),
            ]
        );
    }

    #[test]
    fn ignores_unsupported_forms_and_records() {
        for contents in [
            "{\"name\":\"app\",\"version\":\"1.0.0\"}\n",
            "{\"overrides\":[{\"name\":\"zlib\",\"version\":\"1.2.13\"}]}\n",
            "{\"features\":{\"tools\":{\"dependencies\":[\"ninja\"]}}}\n",
            "{\"dependencies\":[\"\"]}\n",
            "{\"dependencies\":[{\"name\":\"\"}]}\n",
            "{\"dependencies\":[{\"name\":\"zlib\",\"version>=\":\"\"}]}\n",
            "{\"dependencies\":[{\"name\":\"zlib\",\"version>=\":1}]}\n",
            "{\"dependencies\":[{\"version>=\":\"1.2.13\"}]}\n",
            "{\"dependencies\":[42]}\n",
            "{\"dependencies\":{\"fmt\":\"1.0.0\"}}\n",
            "{\"builtin-baseline\":\"\"}\n",
            "{\"builtin-baseline\":42}\n",
        ] {
            assert!(parse_vcpkg_json(contents).unwrap().is_empty(), "{contents}");
        }
    }

    #[test]
    fn malformed_vcpkg_json_returns_nothing() {
        for junk in [
            "{\"dependencies\":[\"fmt\",]}\n",
            "{\"builtin-baseline\":\"abc\"",
            "{",
            "}",
            "\u{0000}\u{0001}",
            "}}}",
            "\r\n\r\n",
        ] {
            assert!(parse_vcpkg_json(junk).unwrap().is_empty(), "{junk}");
        }
    }

    #[test]
    fn reads_object_dependencies_and_ignores_options() {
        assert_eq!(
            parse_vcpkg_json(
                "{\"dependencies\":[{\"name\":\"zlib\",\"version>=\":\"1.2.13\",\"default-features\":false,\"host\":true}]}\n"
            )
            .unwrap(),
            vec![json!({"kind": "vcpkg-dependency", "name": "zlib", "value": "1.2.13", "line": 1})]
        );
        assert_eq!(
            parse_vcpkg_json(
                "{\"dependencies\":[{\"name\":\"openssl\",\"platform\":\"windows\"}]}\n"
            )
            .unwrap(),
            vec![json!({"kind": "vcpkg-dependency", "name": "openssl", "line": 1})]
        );
    }

    #[test]
    fn handles_crlf_and_bounds() {
        let contents = "{\r\n  \"builtin-baseline\": \"abc123\",\r\n\r\n  \"dependencies\": [\r\n    \"fmt\"\r\n  ]\r\n}\r\n";
        assert_eq!(
            parse_vcpkg_json(contents).unwrap(),
            vec![
                json!({"kind": "vcpkg-baseline", "value": "abc123", "line": 2}),
                json!({"kind": "vcpkg-dependency", "name": "fmt", "line": 5}),
            ]
        );
        let oversized = "x".repeat(MAXIMUM_INPUT_BYTES + 1);
        assert!(parse_vcpkg_json(&oversized).unwrap().is_empty());
    }
}
