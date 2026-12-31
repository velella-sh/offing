//! Port of `src/sdk.ts`.

use crate::port::required::{CoreResult, JsError, js_trim};
use crate::types::DetectorLimits;
use serde_json::Value;
use std::sync::LazyLock;

/// The detector interface version an adapter must declare to run.
pub const DETECTOR_API_VERSION: &str = "offing.detector.v1";

/// The limits of `offing.detector.v1`.
pub static DETECTOR_LIMITS: LazyLock<DetectorLimits> = LazyLock::new(|| DetectorLimits {
    maximum_file_bytes: 1_000_000.0,
    maximum_directory_depth: 32.0,
    vendored_directories: vec![
        ".venv".into(),
        "build".into(),
        "dist".into(),
        "node_modules".into(),
        "target".into(),
        "vendor".into(),
        "venv".into(),
    ],
});

/// Thrown when a detector does not satisfy the current API contract.
pub fn detector_compatibility_error_new(message: &str) -> CoreResult<Value> {
    Ok(serde_json::json!({
        "name": "DetectorCompatibilityError",
        "message": message,
    }))
}

pub fn is_record(value: &Value) -> CoreResult<bool> {
    Ok(value.is_object())
}

pub fn is_non_empty_string(value: &Value) -> CoreResult<bool> {
    Ok(value.as_str().is_some_and(|text| !js_trim(text).is_empty()))
}

fn non_empty_string(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !js_trim(text).is_empty())
}

fn is_migration_guidance(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let constraints_valid = object
        .get("constraints")
        .and_then(Value::as_array)
        .is_some_and(|constraints| {
            !constraints.is_empty() && constraints.iter().all(non_empty_string)
        });
    let Some(steps) = object.get("steps").and_then(Value::as_array) else {
        return false;
    };
    if steps.is_empty() {
        return false;
    }
    let verification_valid = object
        .get("verification")
        .and_then(Value::as_array)
        .is_some_and(|verification| {
            !verification.is_empty()
                && verification.iter().all(|item| {
                    item.as_object().is_some_and(|item| {
                        non_empty_string(item.get("command").unwrap_or(&Value::Null))
                            && non_empty_string(item.get("purpose").unwrap_or(&Value::Null))
                    })
                })
        });
    if !constraints_valid || !verification_valid {
        return false;
    }
    let mut ids = std::collections::HashSet::new();
    steps.iter().all(|step| {
        let Some(step) = step.as_object() else {
            return false;
        };
        let id = step.get("id").unwrap_or(&Value::Null);
        let targets = step.get("targets").and_then(Value::as_str);
        non_empty_string(id)
            && non_empty_string(step.get("title").unwrap_or(&Value::Null))
            && non_empty_string(step.get("instructions").unwrap_or(&Value::Null))
            && matches!(targets, Some("declaration" | "usages" | "all"))
            && ids.insert(id.as_str().unwrap_or("").to_owned())
    })
}

fn severity_value(value: &Value) -> bool {
    matches!(
        value.as_str(),
        Some("critical" | "high" | "medium" | "low" | "info")
    )
}

/// Narrows an unknown value to a lifecycle rule that carries the required evidence.
pub fn is_deprecation_rule(value: &Value) -> CoreResult<bool> {
    let Some(object) = value.as_object() else {
        return Ok(false);
    };
    if !["id", "ecosystem", "title", "summary"].iter().all(|key| {
        object
            .get(*key)
            .and_then(Value::as_str)
            .is_some_and(|text| !js_trim(text).is_empty())
    }) {
        return Ok(false);
    }
    if !object.get("severity").is_some_and(severity_value) {
        return Ok(false);
    }
    let Some(sources) = object.get("sources").and_then(Value::as_array) else {
        return Ok(false);
    };
    if sources.is_empty() {
        return Ok(false);
    }
    if let Some(replacement) = object.get("replacement")
        && replacement
            .as_str()
            .is_none_or(|text| js_trim(text).is_empty())
    {
        return Ok(false);
    }
    if let Some(deadline) = object.get("deadline")
        && deadline
            .as_str()
            .is_none_or(|text| js_trim(text).is_empty())
    {
        return Ok(false);
    }
    if let Some(migration) = object.get("migration")
        && !is_migration_guidance(migration)
    {
        return Ok(false);
    }
    Ok(sources.iter().all(|source| {
        let Some(source) = source.as_object() else {
            return false;
        };
        let title = source.get("title").and_then(Value::as_str);
        let url = source.get("url").and_then(Value::as_str);
        if !title.is_some_and(|text| !js_trim(text).is_empty())
            || !url.is_some_and(|text| !js_trim(text).is_empty())
        {
            return false;
        }
        match source.get("accessedAt") {
            None => true,
            Some(accessed) => accessed
                .as_str()
                .is_some_and(|text| !js_trim(text).is_empty()),
        }
    }))
}

fn valid_id(id: &str) -> bool {
    if id.is_empty() || id.starts_with('-') || id.ends_with('-') || id.contains("--") {
        return false;
    }
    id.bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Throws unless the value declares the current API version and a valid id and scan function.
pub fn assert_detector_compatible(value: &Value) -> CoreResult<()> {
    let Some(object) = value.as_object() else {
        return Err(compat_error("Detector must be an object."));
    };
    let api_version = object.get("apiVersion");
    if api_version.and_then(Value::as_str) != Some(DETECTOR_API_VERSION) {
        let missing = match api_version {
            None | Some(Value::Null) => "missing".to_owned(),
            Some(other) => crate::port::required::js_string(Some(other)),
        };
        return Err(compat_error(format!(
            "Unsupported detector API: {missing}; expected {DETECTOR_API_VERSION}."
        )));
    }
    let id = object.get("id").and_then(Value::as_str).unwrap_or("");
    if id.is_empty() || !valid_id(id) {
        return Err(compat_error(
            "Detector id must contain lowercase letters, numbers, and single hyphens.",
        ));
    }
    if !is_function_value(object.get("scan")) {
        return Err(compat_error("Detector scan must be a function."));
    }
    Ok(())
}

/// JSON boundary stand-in for a JavaScript function: {"$function": true}. The replay adapter
/// revives that marker to a real function before calling the baseline, so both sides see a callable.
fn is_function_value(value: Option<&Value>) -> bool {
    value.and_then(Value::as_object).is_some_and(|object| {
        object.len() == 1 && object.get("$function") == Some(&Value::Bool(true))
    })
}

fn compat_error(message: impl Into<String>) -> JsError {
    JsError::new("DetectorCompatibilityError", message)
}

/// Checks a native detector at definition time and returns the same callable detector.
pub fn define_detector<D: crate::types::Detector>(detector: D) -> CoreResult<D> {
    let api_version = detector.api_version();
    if api_version != DETECTOR_API_VERSION {
        let missing = if api_version.is_empty() {
            "missing".to_owned()
        } else {
            api_version.to_owned()
        };
        return Err(compat_error(format!(
            "Unsupported detector API: {missing}; expected {DETECTOR_API_VERSION}."
        )));
    }
    if detector.id().is_empty() || !valid_id(detector.id()) {
        return Err(compat_error(
            "Detector id must contain lowercase letters, numbers, and single hyphens.",
        ));
    }
    Ok(detector)
}

/// JSON boundary used by the recording adapter; keeps the `$function` marker for `scan`.
pub fn define_detector_value(adapter: &Value) -> CoreResult<Value> {
    assert_detector_compatible(adapter)?;
    Ok(adapter.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Detector;
    use serde_json::json;

    #[test]
    fn rejects_bad_detectors_with_baseline_messages() {
        assert_eq!(
            assert_detector_compatible(&json!(1)).unwrap_err().message,
            "Detector must be an object."
        );
        let error = assert_detector_compatible(&json!({})).unwrap_err();
        assert_eq!(error.name, "DetectorCompatibilityError");
        assert_eq!(
            error.message,
            "Unsupported detector API: missing; expected offing.detector.v1."
        );
        let error =
            assert_detector_compatible(&json!({"apiVersion": DETECTOR_API_VERSION, "id": "Bad"}))
                .unwrap_err();
        assert_eq!(
            error.message,
            "Detector id must contain lowercase letters, numbers, and single hyphens."
        );
    }

    #[test]
    fn validates_rules_and_limits() {
        let rule = json!({
            "id": "npm.foo", "ecosystem": "npm", "title": "Foo", "summary": "Bar",
            "severity": "high", "sources": [{"title": "S", "url": "https://x"}]
        });
        assert!(is_deprecation_rule(&rule).unwrap());
        assert!(!is_deprecation_rule(&json!({})).unwrap());
        assert_eq!(DETECTOR_LIMITS.maximum_file_bytes, 1_000_000.0);
        let migration = json!({
            "constraints": ["Keep behavior."],
            "steps": [{
                "id": "one", "title": "One", "instructions": "Do it.", "targets": "declaration"
            }],
            "verification": [{"command": "npm test", "purpose": "Check."}]
        });
        let with_migration = json!({
            "id": "npm.foo", "ecosystem": "npm", "title": "Foo", "summary": "Bar",
            "severity": "high", "sources": [{"title": "S", "url": "https://x"}],
            "migration": migration
        });
        assert!(is_deprecation_rule(&with_migration).unwrap());
        let mut empty_steps = with_migration.clone();
        empty_steps["migration"]["steps"] = json!([]);
        assert!(!is_deprecation_rule(&empty_steps).unwrap());
        let mut empty_verification = with_migration;
        empty_verification["migration"]["verification"] = json!([]);
        assert!(!is_deprecation_rule(&empty_verification).unwrap());
    }

    #[test]
    fn accepts_only_function_markers_for_scan() {
        let base = json!({
            "apiVersion": DETECTOR_API_VERSION,
            "id": "valid-detector"
        });
        assert_eq!(
            assert_detector_compatible(&base).unwrap_err().message,
            "Detector scan must be a function."
        );
        let mut wrong = base.clone();
        wrong["scan"] = json!("not-a-function");
        assert_eq!(
            assert_detector_compatible(&wrong).unwrap_err().message,
            "Detector scan must be a function."
        );
        let mut zero = base.clone();
        zero["scan"] = json!(0);
        assert_eq!(
            assert_detector_compatible(&zero).unwrap_err().message,
            "Detector scan must be a function."
        );
        let mut callable = base;
        callable["scan"] = json!({"$function": true});
        assert!(assert_detector_compatible(&callable).is_ok());
    }

    struct TestDetector {
        id: String,
        api_version: String,
        inputs: Option<crate::types::DetectorInputs>,
        scans: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl crate::types::Detector for TestDetector {
        fn id(&self) -> &str {
            &self.id
        }

        fn api_version(&self) -> &str {
            &self.api_version
        }

        fn inputs(&self) -> Option<&crate::types::DetectorInputs> {
            self.inputs.as_ref()
        }

        fn scan(
            &self,
            _context: &crate::types::DetectorContext,
        ) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
            self.scans.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(vec![
                serde_json::from_value(json!({
                    "id": "fixture:package.json:1",
                    "ruleId": "fixture.rule",
                    "title": "Fixture",
                    "summary": "Fixture summary",
                    "severity": "high",
                    "location": {"path": "package.json", "line": 1},
                    "sources": [{"title": "Source", "url": "https://example.com"}]
                }))
                .map_err(|_| crate::Unimplemented {
                    module: "sdk",
                    function: "test",
                })?,
            ])
        }
    }

    #[test]
    fn define_detector_validates_and_returns_the_same_callable_detector() {
        let scans = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let inputs = crate::types::DetectorInputs {
            file_names: Some(vec!["package.json".into()]),
            extensions: None,
            directories: None,
            source_extensions: None,
        };
        let detector = TestDetector {
            id: "test-detector".into(),
            api_version: DETECTOR_API_VERSION.into(),
            inputs: Some(inputs.clone()),
            scans: std::sync::Arc::clone(&scans),
        };
        let defined = define_detector(detector).unwrap();
        assert_eq!(defined.id(), "test-detector");
        assert_eq!(defined.api_version(), DETECTOR_API_VERSION);
        assert_eq!(defined.inputs(), Some(&inputs));
        let findings = defined
            .scan(&crate::types::DetectorContext {
                root: "/repo".into(),
                scanned_at: Some("2026-10-01T00:00:00.000Z".into()),
            })
            .unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "fixture.rule");
        assert_eq!(scans.load(std::sync::atomic::Ordering::SeqCst), 1);

        let bad_api = TestDetector {
            id: "test-detector".into(),
            api_version: "wrong".into(),
            inputs: None,
            scans: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        };
        assert_eq!(
            define_detector(bad_api).err().unwrap().message,
            "Unsupported detector API: wrong; expected offing.detector.v1."
        );
        let bad_id = TestDetector {
            id: "Bad".into(),
            api_version: DETECTOR_API_VERSION.into(),
            inputs: None,
            scans: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        };
        assert_eq!(
            define_detector(bad_id).err().unwrap().message,
            "Detector id must contain lowercase letters, numbers, and single hyphens."
        );
    }
}
