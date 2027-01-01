//! Port of `src/fleet-forecast/capture.ts`.

use serde_json::Value;

use crate::port::codeowners::{
    CODEOWNERS_LOCATIONS, GITLAB_CODEOWNERS_LOCATIONS, owners_of, parse_codeowners,
};
use crate::port::ebb_data::bundled_rules;
use crate::port::forecast::no_data_components;
use crate::port::package_files::read_bounded_file;
use crate::port::required::{CoreResult, JsError};
use crate::types::ScanResult;

/// ```typescript
/// ownershipLocations(gitlab: boolean): readonly string[]
/// ```
pub fn ownership_locations(gitlab: bool) -> Vec<String> {
    if gitlab {
        GITLAB_CODEOWNERS_LOCATIONS
            .iter()
            .map(|value| (*value).to_owned())
            .collect()
    } else {
        CODEOWNERS_LOCATIONS
            .iter()
            .map(|value| (*value).to_owned())
            .collect()
    }
}

/// ```typescript
/// repositoryCodeowners(root: string, gitlab: boolean)
/// ```
pub fn repository_codeowners(
    root: &str,
    gitlab: bool,
) -> CoreResult<Vec<crate::port::codeowners::CodeownersRule>> {
    for location in ownership_locations(gitlab) {
        let path = std::path::Path::new(root).join(&location);
        let path_text = path.to_string_lossy().into_owned();
        if let Some(file) = read_bounded_file(&path_text)? {
            let contents = file
                .get("contents")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            return parse_codeowners(&contents, Some(if gitlab { "gitlab" } else { "github" }));
        }
    }
    Ok(Vec::new())
}

fn valid_codeowner(owner: &str) -> bool {
    static PATTERN: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let pattern = PATTERN.get_or_init(|| {
        regex::Regex::new(r"(?i)^(?:@@?[a-z0-9][a-z0-9_./-]*|[^@\s]+@[^@\s]+)$").unwrap()
    });
    pattern.is_match(owner)
}

fn deadline_string(value: Option<&Value>) -> Option<String> {
    let Some(Value::String(text)) = value else {
        return None;
    };
    velella_ebb::registry::is_iso_date(&Value::String(text.clone())).then(|| text.clone())
}

/// ```typescript
/// captureForecast(report: ScanResult, gitlab: boolean): Promise<ForecastCapture>
/// ```
pub fn capture_forecast(report: &ScanResult, gitlab: bool) -> CoreResult<Value> {
    let rules = bundled_rules()?;
    let owners = repository_codeowners(&report.root, gitlab)?;
    let by_path = |path: &str| -> Vec<String> {
        let mut values: Vec<String> = owners_of(&owners, path)
            .unwrap_or_default()
            .into_iter()
            .filter(|owner| valid_codeowner(owner))
            .collect();
        values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
        values
    };
    let mut deadlines: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    for rule in &rules {
        let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        deadlines.insert(id.to_owned(), deadline_string(rule.get("deadline")));
    }
    let mut findings = Vec::new();
    for finding in &report.findings {
        let rule_id = finding.rule_id.clone();
        let deadline = if deadlines.contains_key(&rule_id) {
            deadlines.get(&rule_id).cloned().flatten()
        } else {
            finding.deadline.as_ref().and_then(|text| {
                velella_ebb::registry::is_iso_date(&Value::String(text.clone()))
                    .then(|| text.clone())
            })
        };
        let location = serde_json::to_value(&finding.location)
            .map_err(|error| JsError::error(error.to_string()))?;
        findings.push(serde_json::json!({
            "ruleId": rule_id,
            "location": location,
            "deadline": deadline,
            "owners": by_path(&finding.location.path),
        }));
    }
    let no_data = no_data_components(report, &rules)?
        .into_iter()
        .map(|component| by_path(&component.location.path))
        .collect::<Vec<_>>();
    Ok(serde_json::json!({
        "findings": findings,
        "noData": no_data,
    }))
}

fn assign_owners(matches: &[Value], fallback: &str) -> Vec<Value> {
    if matches.is_empty() {
        vec![Value::String(fallback.to_owned())]
    } else {
        matches.to_vec()
    }
}

/// ```typescript
/// applyFallbackOwners(repositories: readonly ForecastRepository[], owners: Readonly<Record<string, string>>): ForecastRepository[]
/// ```
pub fn apply_fallback_owners(repositories: &[Value], owners: &Value) -> CoreResult<Vec<Value>> {
    let owner_map = owners.as_object().cloned().unwrap_or_default();
    let mut result = Vec::with_capacity(repositories.len());
    for repository in repositories {
        let host = repository
            .get("host")
            .cloned()
            .unwrap_or(Value::String(String::new()));
        let name = repository
            .get("repository")
            .cloned()
            .unwrap_or(Value::String(String::new()));
        let Some(evidence) = repository.get("evidence").filter(|value| !value.is_null()) else {
            result.push(serde_json::json!({"host": host, "repository": name}));
            continue;
        };
        let repository_name = repository
            .get("repository")
            .and_then(Value::as_str)
            .unwrap_or("");
        let fallback = owner_map
            .get(repository_name)
            .and_then(Value::as_str)
            .unwrap_or(crate::port::fleet_forecast::model::UNOWNED);
        let mut findings = Vec::new();
        if let Some(list) = evidence.get("findings").and_then(Value::as_array) {
            for finding in list {
                let mut mapped = finding.as_object().cloned().unwrap_or_default();
                let matches = finding
                    .get("owners")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                mapped.insert(
                    "owners".into(),
                    Value::Array(assign_owners(&matches, fallback)),
                );
                findings.push(Value::Object(mapped));
            }
        }
        let mut no_data = Vec::new();
        if let Some(list) = evidence.get("noData").and_then(Value::as_array) {
            for item in list {
                let matches = item.as_array().cloned().unwrap_or_default();
                no_data.push(Value::Array(assign_owners(&matches, fallback)));
            }
        }
        result.push(serde_json::json!({
            "host": host,
            "repository": name,
            "evidence": {
                "findings": findings,
                "noData": no_data,
            },
        }));
    }
    Ok(result)
}
