//! Port of `src/engine/resolve.ts`.

use crate::port::collation::locale_compare;
use serde_json::Value;

use crate::port::forecast_version::public_finding;
use crate::port::required::{CoreResult, js_number};
use crate::types::{
    Finding, ScanResult, ScanSelection, UnclassifiedReference, UnclassifiedSummary,
};

/// Whether `value` (an ecosystem id or a rule-id prefix like `npm.package.request`) matches a rule:
/// it is the ecosystem itself, the full rule id, or a dotted prefix of it.
pub fn scan_selector_matches(value: &str, detector: &str, rule_id: &str) -> CoreResult<bool> {
    Ok(value == detector || rule_id == value || rule_id.starts_with(&format!("{value}.")))
}

/// Keeps only the findings and unclassified references the `--only`/`--exclude` selectors allow.
pub fn apply_scan_selection(
    result: &ScanResult,
    selection: &ScanSelection,
) -> CoreResult<ScanResult> {
    let only = selection.only.clone().unwrap_or_default();
    let exclude = selection.exclude.clone().unwrap_or_default();
    let included = |rule_id: &str, detector: &str| -> CoreResult<bool> {
        let allowed = only.is_empty()
            || only
                .iter()
                .any(|value| scan_selector_matches(value, detector, rule_id).unwrap_or(false));
        let blocked = !exclude.is_empty()
            && exclude
                .iter()
                .any(|value| scan_selector_matches(value, detector, rule_id).unwrap_or(false));
        Ok(allowed && !blocked)
    };
    let mut findings = Vec::new();
    for finding in &result.findings {
        if included(&finding.rule_id, &finding.detector)? {
            findings.push(finding.clone());
        }
    }
    let mut references: Vec<UnclassifiedReference> = Vec::new();
    if let Some(unclassified) = &result.unclassified {
        for reference in &unclassified.references {
            let rule_id = format!("{}.{}", reference.detector, reference.component);
            if included(&rule_id, &reference.detector)? {
                references.push(reference.clone());
            }
        }
    }
    let mut output = result.clone();
    output.findings = findings;
    if result.unclassified.is_some() {
        output.unclassified = Some(UnclassifiedSummary {
            count: references.len() as f64,
            references,
        });
    }
    if !only.is_empty() || !exclude.is_empty() {
        output.selection = Some(selection.clone());
    }
    Ok(output)
}

fn reference_key_text(reference: &UnclassifiedReference) -> String {
    let line = reference
        .location
        .line
        .map(js_number)
        .unwrap_or_else(|| "0".to_owned());
    [
        reference.detector.clone(),
        reference.component.clone(),
        reference.location.path.clone(),
        line,
        reference.reference.clone(),
    ]
    .join(":")
}

/// A stable sort key for an unclassified reference.
pub fn reference_key(reference: &UnclassifiedReference) -> CoreResult<String> {
    Ok(reference_key_text(reference))
}

/// Sorts unclassified references by detector, component, path, line, and reference.
pub fn sort_references(
    references: &[UnclassifiedReference],
) -> CoreResult<Vec<UnclassifiedReference>> {
    let mut sorted: Vec<(String, UnclassifiedReference)> = references
        .iter()
        .map(|reference| (reference_key_text(reference), reference.clone()))
        .collect();
    sorted.sort_by(|left, right| locale_compare(&left.0, &right.0));
    Ok(sorted.into_iter().map(|(_, reference)| reference).collect())
}

fn advisory_values(value: &Value) -> Option<Vec<String>> {
    let items = value.as_array()?;
    Some(
        items
            .iter()
            .map(|item| item.as_str().unwrap_or_default().to_owned())
            .collect(),
    )
}

fn advisories_for(advisories: &Value, rule_id: &str) -> Option<Vec<String>> {
    match advisories {
        Value::Object(map) => map.get(rule_id).and_then(advisory_values),
        Value::Array(entries) => entries.iter().find_map(|entry| {
            let pair = entry.as_array()?;
            if pair.len() < 2 || pair[0].as_str() != Some(rule_id) {
                return None;
            }
            advisory_values(&pair[1])
        }),
        _ => None,
    }
}

/// Adds the advisory ids declared for each finding's rule, when the rule has any.
pub fn with_advisories(findings: &[Finding], advisories: &Value) -> CoreResult<Vec<Finding>> {
    let mut output = Vec::with_capacity(findings.len());
    for finding in findings {
        let ids = advisories_for(advisories, &finding.rule_id).filter(|ids| !ids.is_empty());
        match ids {
            Some(ids) => {
                let mut updated = finding.clone();
                updated.advisory_ids = Some(ids);
                output.push(updated);
            }
            None => output.push(finding.clone()),
        }
    }
    Ok(output)
}

/// Adds advisory ids to raw engine findings before private cache carriers are stripped.
pub fn with_advisories_value(findings: &[Value], advisories: &Value) -> CoreResult<Vec<Value>> {
    let mut output = Vec::with_capacity(findings.len());
    for finding in findings {
        let ids = finding
            .get("ruleId")
            .and_then(Value::as_str)
            .and_then(|rule_id| advisories_for(advisories, rule_id))
            .filter(|ids| !ids.is_empty());
        let Some(ids) = ids else {
            output.push(finding.clone());
            continue;
        };
        let mut map = match finding {
            Value::Object(map) => map.clone(),
            _ => {
                output.push(finding.clone());
                continue;
            }
        };
        map.insert(
            "advisoryIds".into(),
            Value::Array(ids.into_iter().map(Value::String).collect()),
        );
        output.push(Value::Object(map));
    }
    Ok(output)
}

/// Sorts findings by their stable id so output is deterministic.
pub fn sort_findings(findings: &[Finding]) -> CoreResult<Vec<Finding>> {
    let mut output = Vec::with_capacity(findings.len());
    for finding in findings {
        output.push(public_finding(finding)?);
    }
    output.sort_by(|left, right| locale_compare(&left.id, &right.id));
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::forecast_version::{forecast_version, public_finding};
    use crate::port::paid_support::apply_paid_support;
    use crate::types::Severity;
    use serde_json::json;

    #[test]
    fn selectors_and_advisories_match_the_baseline() {
        assert!(scan_selector_matches("npm.package", "npm", "npm.package.x").unwrap());
        assert!(!scan_selector_matches("np", "npm", "npm.package.x").unwrap());
        let mut finding: Finding = serde_json::from_value(json!({
            "id": "a", "ruleId": "npm.x", "detector": "npm", "title": "T", "summary": "S",
            "severity": "low", "confidence": "exact", "location": {"path": "a"}, "sources": []
        }))
        .unwrap();
        finding.advisory_ids = None;
        let result = with_advisories(&[finding], &json!([["npm.x", ["GHSA-1"]]])).unwrap();
        assert_eq!(result[0].advisory_ids, Some(vec!["GHSA-1".to_owned()]));
    }

    #[test]
    fn advisories_are_added_before_private_carriers_are_stripped() {
        let raw = json!({
            "id": "a",
            "ruleId": "npm.x",
            "detector": "npm",
            "title": "T",
            "summary": "S",
            "severity": "low",
            "confidence": "exact",
            "location": {"path": "a"},
            "sources": [],
            "offingForecastVersion": "3.12",
            "offingSupport": {
                "dated": true,
                "options": [{
                    "provider": "ubuntu-pro",
                    "plan": "esm-apps",
                    "distribution": "ubuntu",
                    "release": "24.04",
                    "until": "2034-04-25"
                }]
            }
        });
        let with_adv = with_advisories_value(&[raw], &json!([["npm.x", ["GHSA-1"]]])).unwrap();
        assert_eq!(with_adv[0]["advisoryIds"], json!(["GHSA-1"]));
        let public = public_finding(&with_adv[0]).unwrap();
        assert!(public.get("offingForecastVersion").is_none());
        assert!(public.get("offingSupport").is_none());
        assert_eq!(forecast_version(&public).unwrap().as_deref(), Some("3.12"));
        let finding: Finding = serde_json::from_value(public).unwrap();
        let supported = apply_paid_support(
            &[finding],
            &[json!({
                "provider": "ubuntu-pro",
                "plan": "esm-apps",
                "distribution": "ubuntu",
                "release": "24.04",
                "entitlement": "active"
            })],
            "2025-01-01",
        )
        .unwrap();
        assert_eq!(supported[0].severity, Severity::Low);
        assert_eq!(supported[0].deadline.as_deref(), Some("2034-04-25"));
    }
}
