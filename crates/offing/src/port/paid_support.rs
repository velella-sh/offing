//! Port of `src/paid-support.ts`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde_json::{Map, Value};
use velella_ebb::validate::js::locale_compare;

use crate::port::required::{CoreResult, JsError, js_number, js_string};
use crate::types::Finding;

const SUPPORT_KEY: &str = "offingSupport";
const FORECAST_KEY: &str = "offingForecastVersion";

/// Values are copied in Rust, so private evidence is keyed by the public
/// finding content instead of JavaScript's object identity.
static PAID_EVIDENCE: LazyLock<Mutex<HashMap<String, Value>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn canonical_value(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => {
            out.push_str(&js_number(number.as_f64().unwrap_or(f64::NAN)));
        }
        Value::String(text) => {
            out.push_str(&serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into()));
        }
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                canonical_value(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            entries.sort_by(|left, right| left.0.cmp(right.0));
            out.push('{');
            let mut first = true;
            for (key, item) in entries {
                if key == SUPPORT_KEY || key == FORECAST_KEY {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str(&serde_json::to_string(key).unwrap_or_else(|_| "\"\"".into()));
                out.push(':');
                canonical_value(item, out);
            }
            out.push('}');
        }
    }
}

/// Stable public-content key used for both private side tables.
pub(crate) fn content_key(value: &Value) -> String {
    let mut out = String::new();
    canonical_value(value, &mut out);
    out
}

pub(crate) fn remember_support(key: String, support: Value) {
    PAID_EVIDENCE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(key, support);
}

fn lookup_support(value: &Value) -> Option<Value> {
    PAID_EVIDENCE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(&content_key(value))
        .cloned()
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|number| number != 0.0 && !number.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

/// ```typescript
/// withPaidSupport<T extends object>(finding: T, support: SupportEvidence): T
/// ```
pub fn with_paid_support(finding: &Value, support: &Value) -> CoreResult<Value> {
    remember_support(content_key(finding), support.clone());
    Ok(finding.clone())
}

/// ```typescript
/// cachePaidSupport<T extends object>(finding: T, detection: object): T & Carrier
/// ```
pub fn cache_paid_support(finding: &Value, detection: &Value) -> CoreResult<Value> {
    let support = lookup_support(detection).or_else(|| {
        detection
            .get(SUPPORT_KEY)
            .filter(|value| value.is_object())
            .cloned()
    });
    let Some(support) = support else {
        return Ok(finding.clone());
    };
    remember_support(content_key(finding), support.clone());
    match finding {
        Value::Object(map) => {
            let mut carried = map.clone();
            carried.insert(SUPPORT_KEY.into(), support);
            Ok(Value::Object(carried))
        }
        _ => Ok(finding.clone()),
    }
}

/// Removes the carried evidence from a value and rekeys it by the public content.
pub(crate) fn strip_value_support(value: &Value) -> CoreResult<Value> {
    let Value::Object(map) = value else {
        return Ok(value.clone());
    };
    if !map.contains_key(SUPPORT_KEY) {
        return Ok(value.clone());
    }
    let mut rest = map.clone();
    let support = rest.remove(SUPPORT_KEY).unwrap_or(Value::Null);
    let stripped = Value::Object(rest);
    remember_support(content_key(&stripped), support);
    Ok(stripped)
}

pub trait StripPaidSupport {
    type Output;
    fn strip_paid_support(&self) -> CoreResult<Self::Output>;
}

impl StripPaidSupport for Finding {
    type Output = Finding;
    fn strip_paid_support(&self) -> CoreResult<Finding> {
        // A typed Finding cannot carry the private field; evidence is keyed by its public content.
        Ok(self.clone())
    }
}

impl StripPaidSupport for Value {
    type Output = Value;
    fn strip_paid_support(&self) -> CoreResult<Value> {
        strip_value_support(self)
    }
}

/// ```typescript
/// withoutPaidSupport(finding: Finding): Finding
/// ```
pub fn without_paid_support<F: StripPaidSupport + ?Sized>(finding: &F) -> CoreResult<F::Output> {
    finding.strip_paid_support()
}

pub trait PaidFinding: Sized {
    type Output;
    fn to_paid_json(&self) -> CoreResult<Value>;
    fn from_paid_json(value: Value) -> CoreResult<Self::Output>;
}

impl PaidFinding for Finding {
    type Output = Finding;
    fn to_paid_json(&self) -> CoreResult<Value> {
        serde_json::to_value(self).map_err(|error| JsError::error(error.to_string()))
    }
    fn from_paid_json(value: Value) -> CoreResult<Finding> {
        serde_json::from_value(value).map_err(|error| JsError::error(error.to_string()))
    }
}

impl PaidFinding for Value {
    type Output = Value;
    fn to_paid_json(&self) -> CoreResult<Value> {
        Ok(self.clone())
    }
    fn from_paid_json(value: Value) -> CoreResult<Value> {
        Ok(value)
    }
}

/// ```typescript
/// declared(option: PaidSupport, declaration: SupportDeclaration): boolean
/// ```
pub fn declared(option: &Value, declaration: &Value) -> CoreResult<bool> {
    if declaration.get("entitlement").and_then(Value::as_str) != Some("active") {
        return Ok(false);
    }
    if declaration.get("provider") != option.get("provider") {
        return Ok(false);
    }
    for field in ["plan", "distribution", "release"] {
        if let Some(declared) = declaration.get(field)
            && option.get(field) != Some(declared)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// ```typescript
/// supportName({ provider, plan }: { provider: string; plan?: string }): string
/// ```
pub fn support_name(binding: &Value) -> CoreResult<String> {
    let provider = js_string(binding.get("provider"));
    let plan = binding.get("plan");
    if truthy(plan) {
        Ok(format!("{provider} {}", js_string(plan)))
    } else {
        Ok(provider)
    }
}

/// ```typescript
/// applyPaidSupport(findings: readonly Finding[], declarations: readonly SupportDeclaration[], today: string): Finding[]
/// ```
pub fn apply_paid_support<F: PaidFinding>(
    findings: &[F],
    declarations: &[Value],
    today: &str,
) -> CoreResult<Vec<F::Output>> {
    let mut updated = Vec::with_capacity(findings.len());
    for finding in findings {
        let mut value = finding.to_paid_json()?;
        let support = lookup_support(&value).filter(|support| truthy(Some(support)));
        let Some(support) = support else {
            updated.push(F::from_paid_json(value)?);
            continue;
        };
        let options = support
            .get("options")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut matching: Vec<Value> = Vec::new();
        for option in options {
            let mut matches = false;
            for declaration in declarations {
                if declared(&option, declaration)? {
                    matches = true;
                    break;
                }
            }
            if matches {
                matching.push(option);
            }
        }
        matching.sort_by(|left, right| {
            let left_until = left
                .get("until")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let right_until = right
                .get("until")
                .and_then(Value::as_str)
                .unwrap_or_default();
            locale_compare(left_until, right_until)
        });
        let mut changed = false;
        if let Some(best) = matching.last()
            && let Some(until) = best.get("until").and_then(Value::as_str)
        {
            let previous_deadline = value
                .get("deadline")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if until > previous_deadline.as_str() {
                let severity = if until <= today { "high" } else { "low" };
                let summary = format!(
                    "{} This result relies on {} support until {}.",
                    value
                        .get("summary")
                        .map(|value| js_string(Some(value)))
                        .unwrap_or_else(|| "undefined".into()),
                    support_name(best)?,
                    until
                );
                let mut support_object = Map::new();
                support_object.insert(
                    "provider".into(),
                    best.get("provider").cloned().unwrap_or(Value::Null),
                );
                if let Some(plan) = best.get("plan").filter(|value| truthy(Some(value))) {
                    support_object.insert("plan".into(), plan.clone());
                }
                let map = value.as_object_mut().ok_or_else(|| {
                    JsError::type_error("Cannot create property 'severity' on non-object")
                })?;
                map.insert("severity".into(), Value::String(severity.into()));
                map.insert("deadline".into(), Value::String(until.to_owned()));
                map.insert("support".into(), Value::Object(support_object));
                map.insert("summary".into(), Value::String(summary));
                changed = true;
            }
        }
        if !changed {
            let dated = truthy(support.get("dated"));
            let due = dated
                && value
                    .get("deadline")
                    .and_then(Value::as_str)
                    .is_some_and(|deadline| deadline <= today);
            if due && let Some(map) = value.as_object_mut() {
                map.insert("severity".into(), Value::String("high".into()));
            }
        }
        updated.push(F::from_paid_json(value)?);
    }
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FindingSupport, Severity};
    use serde_json::json;

    fn finding() -> Finding {
        serde_json::from_value(json!({
            "id": "distro.ubuntu.redis:/etc/apt:1",
            "ruleId": "distro.ubuntu.redis",
            "detector": "container",
            "title": "Redis support",
            "summary": "redis 7.0 is not supported.",
            "severity": "high",
            "confidence": "exact",
            "location": { "path": "/var/lib/dpkg/status", "line": 1 },
            "deadline": "2024-01-01",
            "sources": [{ "title": "Source", "url": "https://example.com" }]
        }))
        .unwrap()
    }

    #[test]
    fn declared_matches_active_provider_and_optional_fields() {
        let option = json!({
            "provider": "ubuntu-pro", "plan": "esm-apps",
            "distribution": "ubuntu", "release": "24.04", "until": "2034-04-25"
        });
        assert!(
            declared(
                &option,
                &json!({"provider": "ubuntu-pro", "entitlement": "active"})
            )
            .unwrap()
        );
        assert!(
            declared(
                &option,
                &json!({
                    "provider": "ubuntu-pro", "plan": "esm-apps", "entitlement": "active"
                })
            )
            .unwrap()
        );
        assert!(
            !declared(
                &option,
                &json!({"provider": "ubuntu-pro", "entitlement": "inactive"})
            )
            .unwrap()
        );
        assert!(
            !declared(
                &option,
                &json!({
                    "provider": "ubuntu-pro", "plan": "esm-legacy", "entitlement": "active"
                })
            )
            .unwrap()
        );
        assert!(
            !declared(
                &option,
                &json!({
                    "provider": "ubuntu-pro", "release": "22.04", "entitlement": "active"
                })
            )
            .unwrap()
        );
    }

    #[test]
    fn support_name_uses_nonempty_plan() {
        assert_eq!(
            support_name(&json!({"provider": "ubuntu-pro"})).unwrap(),
            "ubuntu-pro"
        );
        assert_eq!(
            support_name(&json!({"provider": "ubuntu-pro", "plan": "esm-apps"})).unwrap(),
            "ubuntu-pro esm-apps"
        );
        assert_eq!(
            support_name(&json!({"provider": "ubuntu-pro", "plan": ""})).unwrap(),
            "ubuntu-pro"
        );
    }

    #[test]
    fn cache_carries_evidence_and_apply_updates_best_declared_option() {
        let finding = finding();
        let finding_value = serde_json::to_value(&finding).unwrap();
        let support = json!({
            "dated": true,
            "options": [
                {"provider": "ubuntu-pro", "plan": "esm-apps", "distribution": "ubuntu", "release": "24.04", "until": "2034-04-25"},
                {"provider": "ubuntu-pro", "plan": "esm-apps", "distribution": "ubuntu", "release": "24.04", "until": "2030-01-01"}
            ]
        });
        with_paid_support(&finding_value, &support).unwrap();
        let cached = cache_paid_support(&finding_value, &finding_value).unwrap();
        assert_eq!(cached["offingSupport"], support);
        let applied = apply_paid_support(
            std::slice::from_ref(&finding),
            &[json!({"provider": "ubuntu-pro", "entitlement": "active"})],
            "2026-07-01",
        )
        .unwrap();
        assert_eq!(applied[0].severity, Severity::Low);
        assert_eq!(applied[0].deadline.as_deref(), Some("2034-04-25"));
        assert_eq!(
            applied[0].support,
            Some(FindingSupport {
                provider: "ubuntu-pro".into(),
                plan: Some("esm-apps".into())
            })
        );
        assert_eq!(
            applied[0].summary,
            "redis 7.0 is not supported. This result relies on ubuntu-pro esm-apps support until 2034-04-25."
        );
        let inactive = apply_paid_support(
            std::slice::from_ref(&finding),
            &[json!({"provider": "ubuntu-pro", "entitlement": "inactive"})],
            "2026-07-01",
        )
        .unwrap();
        assert_eq!(inactive[0].deadline.as_deref(), Some("2024-01-01"));
        assert_eq!(inactive[0].severity, Severity::High);
    }

    #[test]
    fn expired_support_deadline_and_due_dated_finding_become_high() {
        let mut finding = finding();
        finding.id = "distro.ubuntu.redis:expired".into();
        let value = serde_json::to_value(&finding).unwrap();
        with_paid_support(
            &value,
            &json!({
                "dated": true,
                "options": [{
                    "provider": "ubuntu-pro", "plan": "esm-apps",
                    "distribution": "ubuntu", "release": "24.04", "until": "2025-01-01"
                }]
            }),
        )
        .unwrap();
        let applied = apply_paid_support(
            &[finding],
            &[json!({"provider": "ubuntu-pro", "entitlement": "active"})],
            "2026-07-01",
        )
        .unwrap();
        assert_eq!(applied[0].severity, Severity::High);
        assert_eq!(applied[0].deadline.as_deref(), Some("2025-01-01"));
        let due_finding: Finding = serde_json::from_value(json!({
            "id": "due",
            "ruleId": "npm.x",
            "detector": "npm",
            "title": "Due",
            "summary": "S",
            "severity": "medium",
            "confidence": "exact",
            "location": { "path": "package.json", "line": 1 },
            "deadline": "2026-10-01",
            "sources": [{ "title": "S", "url": "https://example.com" }]
        }))
        .unwrap();
        let due_value = serde_json::to_value(&due_finding).unwrap();
        with_paid_support(
            &due_value,
            &json!({"dated": true, "options": [{
                "provider": "Acme", "plan": "Pro", "distribution": "nodejs",
                "release": "18", "until": "2026-01-01"
            }]}),
        )
        .unwrap();
        let due_applied = apply_paid_support(
            &[due_finding],
            &[json!({"provider": "Acme", "plan": "Pro", "entitlement": "active"})],
            "2026-10-16",
        )
        .unwrap();
        assert_eq!(due_applied[0].severity, Severity::High);
    }

    #[test]
    fn cache_without_evidence_returns_finding_unchanged() {
        let raw = json!({"id": "x"});
        assert_eq!(
            cache_paid_support(&raw, &json!({"id": "detection"})).unwrap(),
            raw
        );
        assert_eq!(
            without_paid_support(&finding()).unwrap().id,
            "distro.ubuntu.redis:/etc/apt:1"
        );
    }
}
