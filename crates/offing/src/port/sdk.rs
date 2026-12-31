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

fn is_migration_guidance(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let steps = object.get("steps").and_then(Value::as_array);
    let verification = object.get("verification").and_then(Value::as_array);
    let steps_valid = steps.is_some_and(|steps| {
        steps.iter().all(|step| {
            step.as_object().is_some_and(|step| {
                step.get("title").and_then(Value::as_str).is_some()
                    && step.get("instructions").and_then(Value::as_str).is_some()
            })
        })
    });
    let verify_valid = verification.is_some_and(|verification| {
        verification.iter().all(|item| {
            item.as_object().is_some_and(|item| {
                item.get("command").and_then(Value::as_str).is_some()
                    && item.get("purpose").and_then(Value::as_str).is_some()
            })
        })
    });
    steps_valid && verify_valid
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
    if !object.get("scan").is_some_and(|scan| !scan.is_null()) {
        return Err(compat_error("Detector scan must be a function."));
    }
    Ok(())
}

fn compat_error(message: impl Into<String>) -> JsError {
    JsError::new("DetectorCompatibilityError", message)
}

/// Checks a detector at definition time and returns it.
pub fn define_detector(adapter: &Value) -> CoreResult<Value> {
    assert_detector_compatible(adapter)?;
    Ok(adapter.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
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
    }
}
