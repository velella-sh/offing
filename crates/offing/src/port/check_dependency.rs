//! Port of `src/check-dependency.ts`.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};
use velella_ebb::check::CheckOptions;
use velella_ebb::create::{EbbInstance, EcosystemInput, create_ebb};
use velella_ebb::errors::{EbbError, EbbErrorCode};
use velella_ebb::purl::{PackageUrl, identity_of, parse_purl};
use velella_ebb::rule_match::Rule;

use crate::port::ebb_data::{
    active_data_generation, bundled_rules, get_data_status, load_data_file,
};
use crate::port::lifecycle_event::{is_support_phase_milestone, report_lifecycle_event_text};
use crate::port::offing_error::{PortError, PortResult};
use crate::port::required::{JsError, js_string};
use crate::port::usage_log::record_check;

/// Identifies the schema a dependency check result conforms to.
pub const CHECK_SCHEMA_VERSION: &str = "offing.check.v1";

pub const SEVERITY_VALUES: [&str; 5] = ["info", "low", "medium", "high", "critical"];

/// Thrown when the input cannot be checked, such as an invalid PURL or version.
pub fn check_dependency_error(message: impl Into<String>) -> PortError {
    PortError::named("CheckDependencyError", "invalid-purl", message)
}

fn from_js(error: JsError) -> PortError {
    PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn ebb_error(error: EbbError) -> PortError {
    let name = match error.code {
        EbbErrorCode::InvalidPurl => "PurlError",
        EbbErrorCode::InvalidVersion => "VersError",
        _ => "EbbError",
    };
    PortError::named(name, error.code.as_str(), error.message)
}

fn severity_rank(severity: &str) -> Option<usize> {
    SEVERITY_VALUES.iter().position(|value| *value == severity)
}

fn by_severity(left: &Value, right: &Value) -> Ordering {
    let rank = |value: &Value| {
        value
            .get("severity")
            .and_then(Value::as_str)
            .and_then(severity_rank)
            .unwrap_or(0)
    };
    rank(right).cmp(&rank(left)).then_with(|| {
        let left_id = left.get("ruleId").and_then(Value::as_str).unwrap_or("");
        let right_id = right.get("ruleId").and_then(Value::as_str).unwrap_or("");
        left_id.encode_utf16().cmp(right_id.encode_utf16())
    })
}

fn to_finding(rule: &Rule, match_value: Option<&Value>) -> Value {
    let mut finding = Map::new();
    finding.insert("ruleId".into(), Value::String(rule.id.clone()));
    finding.insert("ecosystem".into(), Value::String(rule.ecosystem.clone()));
    finding.insert(
        "event".into(),
        Value::String(report_lifecycle_event_text(rule.event.as_str())),
    );
    finding.insert(
        "severity".into(),
        Value::String(rule.severity.as_str().to_owned()),
    );
    finding.insert("title".into(), Value::String(rule.title.clone()));
    finding.insert("summary".into(), Value::String(rule.summary.clone()));
    if let Some(replacement) = rule
        .replacement
        .as_deref()
        .filter(|replacement| !replacement.is_empty())
    {
        finding.insert("replacement".into(), Value::String(replacement.to_owned()));
    }
    let deadline = match match_value {
        Some(matched) => matched
            .get("date")
            .and_then(Value::as_str)
            .filter(|deadline| !deadline.is_empty()),
        None => rule
            .deadline
            .as_deref()
            .filter(|deadline| !deadline.is_empty()),
    };
    if let Some(deadline) = deadline {
        finding.insert("deadline".into(), Value::String(deadline.to_owned()));
    }
    finding.insert("affectedVersions".into(), Value::String(rule.vers.clone()));
    let sources = match match_value {
        Some(matched) => matched
            .get("sources")
            .cloned()
            .or_else(|| rule.raw.get("sources").cloned())
            .unwrap_or_else(|| Value::Array(Vec::new())),
        None => rule
            .raw
            .get("sources")
            .cloned()
            .or_else(|| serde_json::to_value(&rule.sources).ok())
            .unwrap_or_else(|| Value::Array(Vec::new())),
    };
    finding.insert("sources".into(), sources);
    if rule.migration.is_some() {
        let migration = rule
            .raw
            .get("migration")
            .cloned()
            .or_else(|| serde_json::to_value(rule.migration.as_ref()).ok())
            .unwrap_or(Value::Null);
        if !migration.is_null() {
            finding.insert("migration".into(), migration);
        }
    }
    Value::Object(finding)
}

pub fn summarize(status: &str, purl: &str, version: Option<&str>, findings: &[Value]) -> String {
    let subject = match version.filter(|version| !version.is_empty()) {
        Some(version) => format!("{purl}@{version}"),
        None => purl.to_owned(),
    };
    match status {
        "affected" => {
            let top = findings.first();
            let title = top
                .and_then(|finding| finding.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let summary = top
                .and_then(|finding| finding.get("summary"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let replacement = top
                .and_then(|finding| finding.get("replacement"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(|value| format!(" Replacement: {value}."))
                .unwrap_or_default();
            format!("{subject}: {title}. {summary}{replacement}")
        }
        "version-dependent" => {
            let verb = if findings.len() == 1 {
                "a lifecycle rule applies".to_owned()
            } else {
                format!("{} lifecycle rules apply", findings.len())
            };
            let ranges = findings
                .iter()
                .map(|finding| {
                    finding
                        .get("affectedVersions")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{subject}: {verb} to some versions ({ranges}). Check again with a version.")
        }
        "not-affected" => {
            format!(
                "{subject}: Offing has rules for this package, and none applies to this version."
            )
        }
        _ => format!(
            "{subject}: Offing has no lifecycle rule for this package. That does not mean it is safe."
        ),
    }
}

fn parse_check_purl(purl: &str) -> PortResult<PackageUrl> {
    parse_purl(purl).map_err(|error| {
        if error.code == EbbErrorCode::InvalidPurl {
            check_dependency_error(error.message)
        } else {
            ebb_error(error)
        }
    })
}

fn parse_input(input: &Value) -> PortResult<(String, Option<String>)> {
    match input {
        Value::String(purl) => Ok((purl.clone(), None)),
        Value::Object(object) => {
            let purl = object
                .get("purl")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let version = match object.get("version") {
                None | Some(Value::Null) => None,
                Some(Value::String(version)) => Some(version.clone()),
                Some(other) => Some(js_string(Some(other))),
            };
            Ok((purl, version))
        }
        _ => Err(check_dependency_error("Expected a package URL input.")),
    }
}

fn evaluate(ebb: &EbbInstance, purl: &str, version: Option<&str>) -> PortResult<Value> {
    let options = CheckOptions::default();
    match ebb.check(purl, version, &options) {
        Ok(result) => Ok(result),
        Err(error) if error.code == EbbErrorCode::InvalidVersion => {
            let unversioned = ebb.check(purl, None, &options).map_err(ebb_error)?;
            if unversioned.get("status").and_then(Value::as_str) == Some("no-data") {
                return Ok(unversioned);
            }
            Err(check_dependency_error(format!(
                "\"{}\" is not a valid version for {purl}: {}",
                version.unwrap_or("undefined"),
                error.message
            )))
        }
        Err(error) => Err(ebb_error(error)),
    }
}

fn report_status(ebb: &EbbInstance, purl: &str, status: &str) -> PortResult<String> {
    if status == "ok" {
        let unversioned = ebb
            .check(purl, None, &CheckOptions::default())
            .map_err(ebb_error)?;
        return Ok(
            if unversioned.get("status").and_then(Value::as_str) == Some("no-data") {
                "no-data"
            } else {
                "not-affected"
            }
            .to_owned(),
        );
    }
    if status == "no-data" || status == "version-dependent" {
        return Ok(status.to_owned());
    }
    Ok("affected".to_owned())
}

fn report_check(ebb: &EbbInstance, purl: &str, version: Option<&str>) -> PortResult<Value> {
    let result = evaluate(ebb, purl, version)?;
    let status_text = result.get("status").and_then(Value::as_str).unwrap_or("");
    let status = report_status(ebb, purl, status_text)?;
    let mut matches: HashMap<String, Value> = HashMap::new();
    for matched in result
        .get("matches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(rule_id) = matched.get("ruleId").and_then(Value::as_str) {
            matches.insert(rule_id.to_owned(), matched.clone());
        }
    }
    let mut candidates: HashSet<String> = HashSet::new();
    for id in result
        .get("candidateRuleIds")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(id) = id.as_str() {
            candidates.insert(id.to_owned());
        }
    }
    let mut findings = Vec::new();
    if !matches.is_empty() || !candidates.is_empty() {
        let rules = ebb.rules_for(purl, None).map_err(ebb_error)?;
        for rule in rules {
            let id = rule.id.as_str();
            if matches.contains_key(id) || candidates.contains(id) {
                findings.push(to_finding(&rule, matches.get(id)));
            }
        }
        findings.sort_by(by_severity);
    }
    let mut check = Map::new();
    check.insert(
        "schemaVersion".into(),
        Value::String(CHECK_SCHEMA_VERSION.to_owned()),
    );
    check.insert("purl".into(), Value::String(purl.to_owned()));
    if let Some(version) = version {
        check.insert("version".into(), Value::String(version.to_owned()));
    }
    check.insert("status".into(), Value::String(status.clone()));
    let top_severity = findings
        .first()
        .and_then(|finding| finding.get("severity"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let message = summarize(&status, purl, version, &findings);
    check.insert("findings".into(), Value::Array(findings));
    if let Some(severity) = top_severity {
        check.insert("severity".into(), Value::String(severity));
    }
    check.insert("message".into(), Value::String(message));
    Ok(Value::Object(check))
}

pub type DependencyChecker = Box<dyn Fn(&Value) -> PortResult<Value>>;

thread_local! {
    static BUNDLED_CHECKER: RefCell<Option<(u64, DependencyChecker)>> = const { RefCell::new(None) };
}

fn with_bundled_checker<T>(run: impl FnOnce(&DependencyChecker) -> PortResult<T>) -> PortResult<T> {
    let generation = active_data_generation();
    BUNDLED_CHECKER.with(|slot| {
        let mut slot = slot.borrow_mut();
        let stale = !matches!(slot.as_ref(), Some((cached, _)) if *cached == generation);
        if stale {
            let rules = bundled_rules().map_err(from_js)?;
            *slot = Some((generation, create_dependency_checker(&rules)));
        }
        let (_, checker) = slot.as_ref().expect("bundled checker was just built");
        run(checker)
    })
}

/// The bundled-rules checker used by package-facing modules that never add `data` or usage records.
pub fn bundled_dependency_checker() -> PortResult<DependencyChecker> {
    Ok(Box::new(|input| {
        with_bundled_checker(|checker| checker(input))
    }))
}

/// Scope Ebb to the caller's registries and preserve Offing's package report categories.
pub fn create_dependency_checker(rules: &[Value]) -> DependencyChecker {
    // Support-phase milestones alone do not contribute to Offing's out-of-support gates.
    let eligible: Vec<Value> = rules
        .iter()
        .filter(|rule| match rule.get("event") {
            Some(event) => !is_support_phase_milestone(event).unwrap_or(false),
            None => true,
        })
        .cloned()
        .collect();
    let ebb = create_ebb(vec![EcosystemInput::Rules(eligible)], None).map_err(ebb_error);
    Box::new(move |input| {
        let ebb = ebb.as_ref().map_err(Clone::clone)?;
        let (purl, version_override) = parse_input(input)?;
        let parsed = parse_check_purl(&purl)?;
        let identity = identity_of(&parsed).map_err(ebb_error)?;
        let version = version_override
            .or_else(|| parsed.version.clone())
            .filter(|version| !version.is_empty());
        report_check(ebb, &identity, version.as_deref())
    })
}

const SYSTEM_REGISTRIES: [&str; 6] = ["nodejs", "python", "go", "java", "dotnet", "terraform"];

/// The rules for the runtimes and tools installed on a machine, which `check` itself does not look up.
pub fn system_tool_rules() -> PortResult<Vec<Value>> {
    let mut rules = Vec::new();
    for name in SYSTEM_REGISTRIES {
        let document = load_data_file(&format!("registry/{name}.json")).map_err(from_js)?;
        if let Some(items) = document.get("rules").and_then(Value::as_array) {
            rules.extend(items.iter().cloned());
        }
    }
    Ok(rules)
}

fn data_info() -> PortResult<Value> {
    let status = get_data_status(None).map_err(from_js)?;
    let mut info = Map::new();
    for key in [
        "source",
        "version",
        "createdAt",
        "reviewedThrough",
        "ageDays",
        "stale",
    ] {
        info.insert(
            key.to_owned(),
            status.get(key).cloned().unwrap_or(Value::Null),
        );
    }
    Ok(Value::Object(info))
}

/// Checks a single package (and optionally one version) against Offing's bundled lifecycle rules,
/// without scanning a repository. Deterministic and offline.
pub fn check_dependency(input: &Value) -> PortResult<Value> {
    let check = with_bundled_checker(|checker| checker(input))?;
    let data = data_info()?;
    let mut result = match check {
        Value::Object(map) => map,
        other => return Err(PortError::plain(format!("Invalid check result: {other}"))),
    };
    result.insert("data".into(), data);
    let result = Value::Object(result);
    let _ = record_check(&result, None, None);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_bundled_checker_matches_check_dependency() {
        let input = serde_json::json!({ "purl": "pkg:npm/request", "version": "2.88.2" });
        let checker = bundled_dependency_checker().unwrap();
        let first = checker(&input).unwrap();
        let second = checker(&input).unwrap();
        assert_eq!(first, second);
        let full = check_dependency(&input).unwrap();
        for key in [
            "schemaVersion",
            "purl",
            "version",
            "status",
            "findings",
            "severity",
            "message",
        ] {
            assert_eq!(first.get(key), full.get(key), "{key}");
        }
    }

    #[test]
    fn severity_ordering_is_descending_then_rule_id() {
        let findings = vec![
            serde_json::json!({"ruleId": "npm.b", "severity": "low"}),
            serde_json::json!({"ruleId": "npm.c", "severity": "critical"}),
            serde_json::json!({"ruleId": "npm.a", "severity": "critical"}),
        ];
        let mut sorted = findings;
        sorted.sort_by(by_severity);
        let ids: Vec<&str> = sorted
            .iter()
            .filter_map(|finding| finding.get("ruleId").and_then(Value::as_str))
            .collect();
        assert_eq!(ids, ["npm.a", "npm.c", "npm.b"]);
    }
}
