//! Port of `src/detectors/kubernetes/api-version.ts`.

use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_API_VERSION_LENGTH: usize = 253 + 1 + 63;

static GROUP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?$").expect("valid group regex"));
static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^v([1-9][0-9]{0,5})(?:(alpha|beta)([1-9][0-9]{0,5}))?$")
        .expect("valid version regex")
});
static KIND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9]{0,62}$").expect("valid kind regex"));
static VERSION_PART: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9.-]*$").expect("valid version part regex"));

/// ```typescript
/// splitApiVersion(value: string): ApiVersion | undefined
/// ```
pub fn split_api_version(value: &str) -> CoreResult<Option<Value>> {
    if value.is_empty() || value.encode_utf16().count() > MAXIMUM_API_VERSION_LENGTH {
        return Ok(None);
    }
    let slash = value.rfind('/');
    let (group, version) = match slash {
        Some(index) => (&value[..index], &value[index + 1..]),
        None => ("", value),
    };
    if slash.is_some() && (group.encode_utf16().count() > 253 || !GROUP.is_match(group)) {
        return Ok(None);
    }
    if !VERSION_PART.is_match(version) {
        return Ok(None);
    }
    Ok(Some(json!({
        "group": group,
        "version": version,
    })))
}

/// ```typescript
/// isKind(value: string): boolean
/// ```
pub fn is_kind(value: &str) -> CoreResult<bool> {
    Ok(KIND.is_match(value))
}

/// ```typescript
/// ruleVersion(version: string): string | undefined
/// ```
pub fn rule_version(version: &str) -> CoreResult<Option<String>> {
    let Some(captures) = VERSION.captures(version) else {
        return Ok(None);
    };
    let major = captures
        .get(1)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let stage = captures.get(2).map(|capture| capture.as_str());
    let number = captures
        .get(3)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    Ok(Some(match stage {
        Some(stage) => format!("{major}.0.0-{stage}.{number}"),
        None => format!("{major}.0.0"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_api_versions() {
        assert_eq!(
            split_api_version("extensions/v1beta1").unwrap(),
            Some(json!({"group": "extensions", "version": "v1beta1"}))
        );
        assert_eq!(
            split_api_version("flowcontrol.apiserver.k8s.io/v1beta3").unwrap(),
            Some(json!({"group": "flowcontrol.apiserver.k8s.io", "version": "v1beta3"}))
        );
        assert_eq!(
            split_api_version("v1").unwrap(),
            Some(json!({"group": "", "version": "v1"}))
        );
        for bad in ["", "/v1", "a/", "A/v1", "a/b/c", "{{ x }}", "a b/v1"] {
            assert_eq!(split_api_version(bad).unwrap(), None, "{bad}");
        }
        let long_group = "a".repeat(300);
        assert_eq!(
            split_api_version(&format!("{long_group}/v1")).unwrap(),
            None
        );
    }

    #[test]
    fn translates_rule_versions() {
        for (version, expected) in [
            ("v1", "1.0.0"),
            ("v2", "2.0.0"),
            ("v1beta1", "1.0.0-beta.1"),
            ("v2beta2", "2.0.0-beta.2"),
            ("v1alpha1", "1.0.0-alpha.1"),
        ] {
            assert_eq!(
                rule_version(version).unwrap().as_deref(),
                Some(expected),
                "{version}"
            );
        }
        for bad in [
            "", "1", "v0", "v01", "v1beta", "v1beta0", "v1gamma1", "V1", "v1beta1x", "latest",
        ] {
            assert_eq!(rule_version(bad).unwrap(), None, "{bad}");
        }
    }

    #[test]
    fn validates_kinds() {
        assert!(is_kind("Pod").unwrap());
        assert!(is_kind("pod").unwrap());
        assert!(!is_kind("").unwrap());
        assert!(!is_kind("1Pod").unwrap());
        assert!(!is_kind(&format!("A{}", "a".repeat(63))).unwrap());
    }
}
