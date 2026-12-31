//! Port of `src/detectors/java/jdk-version.ts`.

use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

const MAXIMUM_MAJOR: u64 = 99;

static VERSION_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([0-9]+)(?:\.([0-9]+))?(?:\.[0-9]+)*(?:[._+-][A-Za-z0-9._+-]*)?$")
        .expect("valid JDK version regex")
});

fn object_from(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

fn number_value(number: f64) -> Value {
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

fn strip_vendor_prefix(value: &str) -> &str {
    let bytes = value.as_bytes();
    let mut index = 0usize;
    let mut best: Option<usize> = None;
    loop {
        if index >= bytes.len() || !bytes[index].is_ascii_alphabetic() {
            break;
        }
        let mut cursor = index + 1;
        while cursor < bytes.len()
            && (bytes[cursor].is_ascii_alphanumeric() || bytes[cursor] == b'_')
        {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b'-' {
            break;
        }
        let end = cursor + 1;
        if end < bytes.len() && bytes[end].is_ascii_digit() {
            best = Some(end);
        }
        index = end;
    }
    match best {
        Some(end) => &value[end..],
        None => value,
    }
}

/// ```typescript
/// parseJdkVersion(text: string): JdkVersion | undefined
/// ```
pub fn parse_jdk_version(text: &str) -> CoreResult<Option<Value>> {
    let trimmed = js_trim(text);
    let value = strip_vendor_prefix(trimmed);
    if value.is_empty() || value.encode_utf16().count() > 64 {
        return Ok(None);
    }
    let Some(captures) = VERSION_PATTERN.captures(value) else {
        return Ok(None);
    };
    let Some(major_text) = captures.get(1) else {
        return Ok(None);
    };
    let Ok(mut major) = major_text.as_str().parse::<u64>() else {
        return Ok(None);
    };
    if major == 1 {
        let Some(minor) = captures.get(2) else {
            return Ok(None);
        };
        let Ok(minor) = minor.as_str().parse::<u64>() else {
            return Ok(None);
        };
        major = minor;
    }
    if !(5..=MAXIMUM_MAJOR).contains(&major) {
        return Ok(None);
    }
    Ok(Some(object_from(vec![("major", Value::from(major))])))
}

/// ```typescript
/// isDynamicVersion(text: string): boolean
/// ```
pub fn is_dynamic_version(text: &str) -> CoreResult<bool> {
    let value = js_trim(text);
    Ok(value.contains("${")
        || value.contains("$(")
        || value.eq_ignore_ascii_case("latest")
        || value.eq_ignore_ascii_case("system")
        || value.eq_ignore_ascii_case("lts")
        || value.eq_ignore_ascii_case("default"))
}

/// ```typescript
/// jdkRuleVersion(major: number): string
/// ```
pub fn jdk_rule_version(major: f64) -> CoreResult<String> {
    let number = crate::port::required::js_number(major);
    Ok(format!("{number}.0.0"))
}

/// ```typescript
/// jdkDeclaration(role: JdkRole, text: string, line: number): JdkDeclaration | DynamicJdkDeclaration | undefined
/// ```
pub fn jdk_declaration(role: &Value, text: &str, line: f64) -> CoreResult<Option<Value>> {
    let value = js_trim(text).to_owned();
    if is_dynamic_version(&value)? {
        return Ok(Some(object_from(vec![
            ("kind", json!("dynamic")),
            ("role", role.clone()),
            ("value", Value::String(value)),
            ("line", number_value(line)),
        ])));
    }
    let Some(parsed) = parse_jdk_version(&value)? else {
        return Ok(None);
    };
    let major = parsed.get("major").cloned().unwrap_or(Value::Null);
    Ok(Some(object_from(vec![
        ("kind", json!("jdk")),
        ("role", role.clone()),
        ("value", Value::String(value)),
        ("major", major),
        ("line", number_value(line)),
    ])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_feature_release_cases() {
        let cases: &[(&str, Option<u64>)] = &[
            ("22", Some(22)),
            ("17.0.2", Some(17)),
            ("1.8", Some(8)),
            ("1.8.0_292", Some(8)),
            ("8", Some(8)),
            ("18.0.2-tem", Some(18)),
            ("temurin-22.0.1", Some(22)),
            ("openjdk-17", Some(17)),
            ("zulu-21.0.1+12", Some(21)),
            ("22-ea", Some(22)),
            ("17.0.2+8", Some(17)),
            ("graalvm-ce-17.0.9", Some(17)),
            ("1", None),
            ("1.", None),
            ("", None),
            ("abc", None),
            ("latest", None),
            ("-tem", None),
            ("4", None),
            ("100", None),
            ("22 extra", None),
            ("1.x", None),
        ];
        for (text, major) in cases {
            let actual = parse_jdk_version(text)
                .unwrap()
                .map(|value| value["major"].as_u64().unwrap());
            assert_eq!(actual, *major, "{text}");
        }
        assert_eq!(jdk_rule_version(22.0).unwrap(), "22.0.0");
    }

    #[test]
    fn recognizes_dynamic_versions() {
        for value in ["${jdk}", "$(JDK)", "latest", "system", "LTS", "default"] {
            assert!(is_dynamic_version(value).unwrap(), "{value}");
        }
        for value in ["22", "temurin-22", "1.8", ""] {
            assert!(!is_dynamic_version(value).unwrap(), "{value}");
        }
    }

    #[test]
    fn builds_declarations() {
        assert_eq!(
            jdk_declaration(&json!("toolchain"), " 20 ", 8.0).unwrap(),
            Some(
                json!({"kind": "jdk", "role": "toolchain", "value": "20", "major": 20, "line": 8})
            )
        );
        assert_eq!(
            jdk_declaration(&json!("compile-level"), "${jdk}", 3.0).unwrap(),
            Some(json!({"kind": "dynamic", "role": "compile-level", "value": "${jdk}", "line": 3}))
        );
        assert_eq!(jdk_declaration(&json!("pin"), "abc", 1.0).unwrap(), None);
    }
}
