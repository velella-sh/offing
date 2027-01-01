//! Port of `src/upgrade/dart-sdk.ts`.

use crate::port::collation::locale_compare;
use crate::port::detectors::dart::parse_pubspec::parse_pubspec;
use crate::port::detectors::dart::parse_pubspec_lock::parse_pubspec_lock;
use crate::port::detectors::special_support::{js_space_pattern, js_trim};
use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::LazyLock;

static FULL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([0-9]+)\.([0-9]+)\.([0-9]+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$")
        .expect("full version")
});
static PREFIX_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^([0-9]+)(?:\.([0-9]+))?(?:\.([0-9]+))?(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$",
    )
    .expect("prefix version")
});
static NUMERIC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9]+$").expect("numeric"));
static WS_SPLIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"\s+")).expect("whitespace split"));

#[derive(Clone, Debug, PartialEq)]
struct DartVersion {
    major: f64,
    minor: f64,
    patch: f64,
    prerelease: Vec<String>,
}

impl DartVersion {
    fn to_json(&self) -> Value {
        json!({
            "major": self.major,
            "minor": self.minor,
            "patch": self.patch,
            "prerelease": self.prerelease,
        })
    }
}

fn from_json(value: &Value) -> DartVersion {
    DartVersion {
        major: value.get("major").and_then(Value::as_f64).unwrap_or(0.0),
        minor: value.get("minor").and_then(Value::as_f64).unwrap_or(0.0),
        patch: value.get("patch").and_then(Value::as_f64).unwrap_or(0.0),
        prerelease: value
            .get("prerelease")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn version_of_typed(major: f64, minor: f64, patch: f64, prerelease: Vec<String>) -> DartVersion {
    DartVersion {
        major,
        minor,
        patch,
        prerelease,
    }
}

pub fn version_of(
    major: f64,
    minor: f64,
    patch: f64,
    prerelease: Option<&[String]>,
) -> CoreResult<Value> {
    Ok(version_of_typed(
        major,
        minor,
        patch,
        prerelease.map(|items| items.to_vec()).unwrap_or_default(),
    )
    .to_json())
}

fn parse_version_typed(text: &str) -> Option<DartVersion> {
    let found = FULL_VERSION.captures(text)?;
    let number = |index: usize| found.get(index)?.as_str().parse::<f64>().ok();
    let prerelease = found
        .get(4)
        .map(|m| m.as_str().split('.').map(str::to_owned).collect())
        .unwrap_or_default();
    Some(version_of_typed(
        number(1)?,
        number(2)?,
        number(3)?,
        prerelease,
    ))
}

pub fn parse_version(text: &str) -> CoreResult<Option<Value>> {
    Ok(parse_version_typed(text).map(|version| version.to_json()))
}

fn parse_target_typed(text: &str) -> Option<(String, DartVersion)> {
    let found = PREFIX_VERSION.captures(text)?;
    let major = found.get(1)?.as_str().parse::<f64>().ok()?;
    let minor = found
        .get(2)
        .and_then(|m| m.as_str().parse::<f64>().ok())
        .unwrap_or(0.0);
    let patch = found
        .get(3)
        .and_then(|m| m.as_str().parse::<f64>().ok())
        .unwrap_or(0.0);
    let prerelease: Vec<String> = found
        .get(4)
        .map(|m| m.as_str().split('.').map(str::to_owned).collect())
        .unwrap_or_default();
    let major_text = js_number(major);
    let minor_text = js_number(minor);
    let patch_text = js_number(patch);
    let normalized = if prerelease.is_empty() {
        format!("{major_text}.{minor_text}.{patch_text}")
    } else {
        format!(
            "{major_text}.{minor_text}.{patch_text}-{}",
            prerelease.join(".")
        )
    };
    Some((
        normalized,
        version_of_typed(major, minor, patch, prerelease),
    ))
}

pub fn parse_target_version(text: &str) -> CoreResult<Option<Value>> {
    Ok(parse_target_typed(text)
        .map(|(text, version)| json!({"text": text, "version": version.to_json()})))
}

fn js_number(number: f64) -> String {
    crate::port::required::js_number(number)
}

fn compare_versions_typed(left: &DartVersion, right: &DartVersion) -> f64 {
    for (left_part, right_part) in [
        (left.major, right.major),
        (left.minor, right.minor),
        (left.patch, right.patch),
    ] {
        if left_part != right_part {
            return left_part - right_part;
        }
    }
    compare_prerelease_typed(&left.prerelease, &right.prerelease)
}

pub fn compare_versions(left: &Value, right: &Value) -> CoreResult<f64> {
    Ok(compare_versions_typed(&from_json(left), &from_json(right)))
}

fn compare_prerelease_identifier_typed(left: Option<&str>, right: Option<&str>) -> f64 {
    let Some(left) = left else {
        return -1.0;
    };
    let Some(right) = right else {
        return 1.0;
    };
    let left_numeric = NUMERIC.is_match(left);
    let right_numeric = NUMERIC.is_match(right);
    if left_numeric != right_numeric {
        return if left_numeric { -1.0 } else { 1.0 };
    }
    if left_numeric {
        let left_number = left.parse::<f64>().unwrap_or(0.0);
        let right_number = right.parse::<f64>().unwrap_or(0.0);
        return left_number - right_number;
    }
    match locale_compare(left, right) {
        std::cmp::Ordering::Less => -1.0,
        std::cmp::Ordering::Greater => 1.0,
        std::cmp::Ordering::Equal => 0.0,
    }
}

pub fn compare_prerelease_identifier(left: Option<&str>, right: Option<&str>) -> CoreResult<f64> {
    Ok(compare_prerelease_identifier_typed(left, right))
}

fn compare_prerelease_typed(left: &[String], right: &[String]) -> f64 {
    if left.is_empty() || right.is_empty() {
        return if left.is_empty() && right.is_empty() {
            0.0
        } else if left.is_empty() {
            1.0
        } else {
            -1.0
        };
    }
    for index in 0..left.len().max(right.len()) {
        let difference = compare_prerelease_identifier_typed(
            left.get(index).map(String::as_str),
            right.get(index).map(String::as_str),
        );
        if difference != 0.0 {
            return difference;
        }
    }
    0.0
}

pub fn compare_prerelease(left: &[String], right: &[String]) -> CoreResult<f64> {
    Ok(compare_prerelease_typed(left, right))
}

fn caret_upper_typed(version: &DartVersion) -> DartVersion {
    if version.major != 0.0 {
        version_of_typed(version.major + 1.0, 0.0, 0.0, Vec::new())
    } else if version.minor != 0.0 {
        version_of_typed(0.0, version.minor + 1.0, 0.0, Vec::new())
    } else {
        version_of_typed(0.0, 0.0, version.patch + 1.0, Vec::new())
    }
}

pub fn caret_upper(version: &Value) -> CoreResult<Value> {
    Ok(caret_upper_typed(&from_json(version)).to_json())
}

fn matches_dart_constraint_typed(version: &str, constraint: &str) -> bool {
    let Some(target) = parse_version_typed(version) else {
        return false;
    };
    let text = js_trim(constraint);
    if text == "any" {
        return true;
    }
    if text.is_empty() {
        return false;
    }
    WS_SPLIT.split(text).all(|term| {
        if let Some(rest) = term.strip_prefix('^') {
            let Some(minimum) = parse_version_typed(rest) else {
                return false;
            };
            return compare_versions_typed(&target, &minimum) >= 0.0
                && compare_versions_typed(&target, &caret_upper_typed(&minimum)) < 0.0;
        }
        let operator = if term.starts_with(">=") {
            ">="
        } else if term.starts_with("<=") {
            "<="
        } else if term.starts_with('>') {
            ">"
        } else if term.starts_with('<') {
            "<"
        } else {
            ""
        };
        let rest = if operator.is_empty() {
            term
        } else {
            &term[operator.len()..]
        };
        let Some(value) = parse_version_typed(rest) else {
            return false;
        };
        let order = compare_versions_typed(&target, &value);
        match operator {
            ">=" => order >= 0.0,
            "<=" => order <= 0.0,
            ">" => order > 0.0,
            "<" => order < 0.0,
            _ => order == 0.0,
        }
    })
}

pub fn matches_dart_constraint(version: &str, constraint: &str) -> CoreResult<bool> {
    Ok(matches_dart_constraint_typed(version, constraint))
}

fn bound(kind: &str, contents: Option<&str>) -> CoreResult<Option<Value>> {
    let Some(contents) = contents else {
        return Ok(None);
    };
    for declaration in parse_pubspec(contents)? {
        if declaration.get("kind").and_then(Value::as_str) == Some(kind) {
            return Ok(Some(json!({
                "value": declaration.get("value").cloned().unwrap_or(Value::Null),
                "line": declaration.get("line").cloned().unwrap_or(json!(0)),
            })));
        }
    }
    Ok(None)
}

fn lock_bound(kind: &str, contents: &str) -> CoreResult<Option<Value>> {
    for declaration in parse_pubspec_lock(contents)? {
        if declaration.get("kind").and_then(Value::as_str) == Some(kind) {
            return Ok(Some(json!({
                "value": declaration.get("value").cloned().unwrap_or(Value::Null),
                "line": declaration.get("line").cloned().unwrap_or(json!(0)),
            })));
        }
    }
    Ok(None)
}

pub fn read_optional(path: &str) -> CoreResult<Option<String>> {
    Ok(std::fs::read(path)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
}

pub fn dart_sdk_analyzer_applies(root: &str) -> CoreResult<bool> {
    Ok(std::fs::metadata(Path::new(root).join("pubspec.lock")).is_ok())
}

pub fn dart_sdk_analyzer_analyze(root: &str, target: &Value) -> CoreResult<Vec<Value>> {
    let runtime = target.get("runtime").and_then(Value::as_str).unwrap_or("");
    let (kind, label, field) = match runtime {
        "dart" => ("dart-sdk", "Dart", "environment.sdk"),
        "flutter" => ("flutter-sdk", "Flutter", "environment.flutter"),
        _ => return Ok(Vec::new()),
    };
    let Some((checked_text, _checked)) =
        parse_target_typed(target.get("version").and_then(Value::as_str).unwrap_or(""))
    else {
        return Ok(Vec::new());
    };
    let lock_contents = read_optional(
        Path::new(root)
            .join("pubspec.lock")
            .to_string_lossy()
            .as_ref(),
    )?
    .unwrap_or_default();
    let resolved = lock_bound(kind, &lock_contents)?;
    let manifest_contents = read_optional(
        Path::new(root)
            .join("pubspec.yaml")
            .to_string_lossy()
            .as_ref(),
    )?;
    let declared = bound(kind, manifest_contents.as_deref())?;
    let mut issues = Vec::new();
    let resolved_value = resolved
        .as_ref()
        .and_then(|value| value.get("value"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if let Some(resolved) = &resolved
        && !matches_dart_constraint_typed(&checked_text, resolved_value)
    {
        issues.push(json!({
            "analyzer": "dart-sdk",
            "level": "blocker",
            "subject": "resolved package set",
            "path": "pubspec.lock",
            "line": resolved.get("line").cloned().unwrap_or(json!(0)),
            "reason": format!("The resolved package set requires {label} {resolved_value}, which excludes {checked_text}."),
            "evidence": {"kind": "lockfile", "value": resolved_value},
        }));
    }
    let declared_value = declared
        .as_ref()
        .and_then(|value| value.get("value"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if let Some(declared) = &declared
        && !matches_dart_constraint_typed(&checked_text, declared_value)
    {
        issues.push(json!({
            "analyzer": "dart-sdk",
            "level": "blocker",
            "subject": field,
            "path": "pubspec.yaml",
            "line": declared.get("line").cloned().unwrap_or(json!(0)),
            "reason": format!("pubspec.yaml requires {label} {declared_value}, which excludes {checked_text}."),
            "evidence": {"kind": "manifest", "value": declared_value},
        }));
    }
    if resolved.is_none() && declared.is_none() {
        issues.push(json!({
            "analyzer": "dart-sdk",
            "level": "unknown",
            "subject": format!("{label} SDK"),
            "path": "pubspec.lock",
            "reason": format!("Neither pubspec.lock nor pubspec.yaml records a {label} SDK bound, so {checked_text} cannot be checked."),
            "evidence": {"kind": "lockfile", "value": "sdks"},
        }));
    }
    Ok(issues)
}
