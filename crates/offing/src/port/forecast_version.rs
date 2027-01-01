//! Port of `src/forecast-version.ts`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde_json::{Map, Value};

use crate::port::paid_support::{
    PaidFinding, cache_paid_support, content_key, strip_value_support, without_paid_support,
};
use crate::port::required::{CoreResult, JsError};
use crate::types::Finding;

const FORECAST_KEY: &str = "offingForecastVersion";

static FORECAST_VERSIONS: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn remember_version(key: String, version: String) {
    FORECAST_VERSIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(key, version);
}

fn lookup_version(value: &Value) -> Option<String> {
    FORECAST_VERSIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(&content_key(value))
        .cloned()
}

/// ```typescript
/// withForecastVersion<T extends object>(finding: T, version: string | undefined): T
/// ```
pub fn with_forecast_version(finding: &Value, version: Option<&str>) -> CoreResult<Value> {
    if let Some(version) = version {
        remember_version(content_key(finding), version.to_owned());
    }
    Ok(finding.clone())
}

/// ```typescript
/// cacheFindingVersion(finding: Finding, detection: object): Finding & CachedVersion
/// ```
pub fn cache_finding_version<F: PaidFinding>(finding: &F, detection: &Value) -> CoreResult<Value> {
    let finding_value = finding.to_paid_json()?;
    let version = lookup_version(detection).or_else(|| {
        detection
            .get(FORECAST_KEY)
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    let mut carried = cache_paid_support(&finding_value, detection)?;
    if let Some(version) = version {
        if let Value::Object(map) = &mut carried {
            map.insert(FORECAST_KEY.into(), Value::String(version.clone()));
        }
        remember_version(content_key(&finding_value), version);
    }
    Ok(carried)
}

pub trait PublicFinding {
    type Output;
    fn to_public(&self) -> CoreResult<Self::Output>;
}

impl PublicFinding for Finding {
    type Output = Finding;
    fn to_public(&self) -> CoreResult<Finding> {
        let value =
            serde_json::to_value(self).map_err(|error| JsError::error(error.to_string()))?;
        let mut map = match value {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        let version = map
            .get(FORECAST_KEY)
            .and_then(Value::as_str)
            .map(str::to_owned);
        map.remove(FORECAST_KEY);
        map.remove("offingSupport");
        if let Some(version) = version {
            remember_version(content_key(&Value::Object(map.clone())), version);
        }
        let cleaned: Finding = serde_json::from_value(Value::Object(map))
            .map_err(|error| JsError::error(error.to_string()))?;
        without_paid_support(&cleaned)
    }
}

impl PublicFinding for Value {
    type Output = Value;
    fn to_public(&self) -> CoreResult<Value> {
        let mut map = match self {
            Value::Object(map) => map.clone(),
            _ => Map::new(),
        };
        let had_forecast = map.contains_key(FORECAST_KEY);
        let forecast = map.remove(FORECAST_KEY);
        let stripped = strip_value_support(&Value::Object(map))?;
        if had_forecast && let Some(Value::String(version)) = forecast {
            remember_version(content_key(&stripped), version);
        }
        Ok(stripped)
    }
}

/// ```typescript
/// publicFinding(finding: Finding): Finding
/// ```
pub fn public_finding<F: PublicFinding>(finding: &F) -> CoreResult<F::Output> {
    finding.to_public()
}

/// ```typescript
/// forecastVersion(finding: object): string | undefined
/// ```
pub fn forecast_version(finding: &Value) -> CoreResult<Option<String>> {
    if finding.get(FORECAST_KEY).is_some() {
        return Ok(None);
    }
    Ok(lookup_version(finding))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn finding() -> Finding {
        serde_json::from_value(json!({
            "id": "container.node.eol-21-and-older:Dockerfile:1",
            "ruleId": "container.node.eol-21-and-older",
            "detector": "container",
            "title": "Node.js 21",
            "summary": "Dockerfile ships node 12.",
            "severity": "high",
            "confidence": "exact",
            "location": { "path": "Dockerfile", "line": 1 },
            "sources": [{ "title": "Source", "url": "https://example.com" }]
        }))
        .unwrap()
    }

    #[test]
    fn records_only_a_given_version_and_returns_it_by_content() {
        let finding = json!({"id": "f1", "summary": "s"});
        with_forecast_version(&finding, Some("12")).unwrap();
        assert_eq!(forecast_version(&finding).unwrap(), Some("12".to_owned()));
        let other = json!({"id": "f2", "summary": "s"});
        assert_eq!(forecast_version(&other).unwrap(), None);
        with_forecast_version(&other, None).unwrap();
        assert_eq!(forecast_version(&other).unwrap(), None);
    }

    #[test]
    fn cache_carries_private_fields_and_public_finding_strips_them() {
        let finding = finding();
        let value = serde_json::to_value(&finding).unwrap();
        let support = json!({
            "dated": true,
            "options": [{
                "provider": "ubuntu-pro", "plan": "esm-apps",
                "distribution": "ubuntu", "release": "24.04", "until": "2034-04-25"
            }]
        });
        crate::port::paid_support::with_paid_support(&value, &support).unwrap();
        with_forecast_version(&value, Some("12.0")).unwrap();
        let cached = cache_finding_version(&finding, &value).unwrap();
        assert_eq!(cached["offingForecastVersion"], "12.0");
        assert_eq!(cached["offingSupport"], support);
        assert_eq!(forecast_version(&cached).unwrap(), None);
        let public = public_finding(&finding).unwrap();
        let public_value = serde_json::to_value(&public).unwrap();
        assert!(public_value.get("offingForecastVersion").is_none());
        assert!(public_value.get("offingSupport").is_none());
        assert_eq!(
            forecast_version(&public_value).unwrap(),
            Some("12.0".to_owned())
        );
    }

    #[test]
    fn minimal_json_roundtrip_keeps_carrier_only_until_public() {
        let input = json!({"id": "x", "ruleId": "npm.x"});
        let finding = with_forecast_version(&input, Some("1.2.3")).unwrap();
        let cached = cache_finding_version(&finding, &finding).unwrap();
        assert_eq!(
            cached,
            json!({"id": "x", "ruleId": "npm.x", "offingForecastVersion": "1.2.3"})
        );
        assert_eq!(
            forecast_version(&finding).unwrap(),
            Some("1.2.3".to_owned())
        );
        let public = public_finding(&cached).unwrap();
        assert_eq!(public, json!({"id": "x", "ruleId": "npm.x"}));
        assert_eq!(forecast_version(&public).unwrap(), Some("1.2.3".to_owned()));
    }
}
