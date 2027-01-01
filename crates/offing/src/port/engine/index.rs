//! Port of `src/engine/index.ts`.

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Map, Value, json};

use crate::port::cache_paths::default_scan_cache_directory;
use crate::port::collation::locale_compare;
use crate::port::config::load_config;
use crate::port::data_text::stale_data_warning;
use crate::port::ebb_data::get_active_data;
use crate::port::engine::detect::{
    DetectOptions, DetectorResult, EngineDetector, FileHashReader, detect_all, detector_version,
    read_current_detections,
};
use crate::port::engine::discover::{list_repository_files, resolve_path};
use crate::port::engine::report::{ScanReport, build_scan_result};
use crate::port::engine::resolve::{sort_findings, sort_references};
use crate::port::forecast_version::public_finding;
use crate::port::kube_target::apply_kube_target;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::osv_advisories::advisory_ids_by_rule_id;
use crate::port::paid_support::apply_paid_support;
use crate::port::required::{CoreResult, JsError};
use crate::port::scan_cache::ScanCache;
use crate::port::self_hosted_labels::apply_self_hosted_labels;
use crate::types::{
    DataInfo, Finding, MultiScanResult, MultiScanResultProjects, MultiScanResultSchemaVersion,
    MultiScanResultTotal, ScanFileSystem, ScanResult, UnclassifiedReference,
};
use velella_ebb::types::domain::DataOrigin;

pub use crate::port::engine::detect::{
    CROSS_FILE_DETECTORS as CROSS_FILE_DETECTOR_IDS, default_confidence,
    should_disable_cache_for_detector,
};
pub use crate::port::engine::discover::{build_scan_coverage, find_repositories};
pub use crate::port::engine::report::render_multi_scan_text as render_multi_scan;
pub use crate::port::engine::report::render_multi_scan_text;
pub use crate::port::engine::resolve::{apply_scan_selection, scan_selector_matches};

#[derive(Default)]
pub struct ScanOptions<'a> {
    /// `Some(false)` keeps the cache even when `OFFING_NO_CACHE=1`; `None` follows the environment.
    /// A custom filesystem without an injected `ScanCache` always avoids the host cache.
    pub no_cache: Option<bool>,
    pub cache_directory: Option<String>,
    pub file_system: Option<&'a dyn ScanFileSystem>,
    pub cache: Option<&'a mut ScanCache>,
    pub scanned_at: Option<String>,
    pub data_version: Option<String>,
    pub repository_settings: Option<Value>,
}

fn process_env() -> Value {
    let mut map = Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn date_millis(value: &str) -> Option<i64> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(value) {
        return Some(parsed.timestamp_millis());
    }
    if let Ok(parsed) = DateTime::parse_from_rfc3339(&format!("{value}T00:00:00Z")) {
        return Some(parsed.timestamp_millis());
    }
    None
}

fn parse_scanned_at(scanned_at: Option<&str>) -> String {
    scanned_at.map(str::to_owned).unwrap_or_else(now_iso)
}

fn no_cache_setting(explicit: Option<bool>, custom_file_system_without_cache: bool) -> bool {
    if custom_file_system_without_cache {
        return true;
    }
    match explicit {
        Some(value) => value,
        None => std::env::var("OFFING_NO_CACHE").as_deref() == Ok("1"),
    }
}

struct ActiveScanData {
    data: Option<DataInfo>,
    warnings: Vec<String>,
    version: String,
}

fn age_days(now_ms: i64, then_ms: i64) -> i64 {
    let diff = now_ms - then_ms;
    if diff <= 0 {
        0
    } else {
        (diff as f64 / 86_400_000.0).floor() as i64
    }
}

fn parse_js_int(value: &str) -> Option<i64> {
    let trimmed = value.trim_start_matches(crate::port::usage::support::is_js_whitespace);
    let mut chars = trimmed.chars().peekable();
    let sign = match chars.peek() {
        Some('-') => {
            chars.next();
            -1
        }
        Some('+') => {
            chars.next();
            1
        }
        _ => 1,
    };
    let mut digits = String::new();
    while let Some(character) = chars.peek() {
        if character.is_ascii_digit() {
            digits.push(*character);
            chars.next();
        } else {
            break;
        }
    }
    if digits.is_empty() {
        return None;
    }
    Some(match digits.parse::<i64>() {
        Ok(number) => sign * number,
        Err(_) if sign < 0 => i64::MIN,
        Err(_) => i64::MAX,
    })
}

fn stale_after_days() -> i64 {
    std::env::var("EBB_DATA_MAX_AGE_DAYS")
        .ok()
        .filter(|value| !value.is_empty())
        .and_then(|value| parse_js_int(&value))
        .filter(|value| *value >= 0)
        .unwrap_or(30)
}

fn data_info_from_info(info: &Value, scanned_at: &str) -> DataInfo {
    let now_ms = date_millis(scanned_at).unwrap_or(0);
    let created_at = info
        .get("createdAt")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let reviewed_through = info
        .get("reviewedThrough")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let basis = created_at
        .clone()
        .unwrap_or_else(|| format!("{reviewed_through}T00:00:00Z"));
    let timestamp = if created_at.is_some() {
        date_millis(&basis).unwrap_or(0)
    } else {
        DateTime::parse_from_rfc3339(&basis)
            .map(|date| date.timestamp_millis())
            .unwrap_or(0)
    };
    let age = age_days(now_ms, timestamp);
    let source = match info.get("source").and_then(Value::as_str) {
        Some("cache") => DataOrigin::Cache,
        Some("pinned") => DataOrigin::Pinned,
        _ => DataOrigin::Bundled,
    };
    DataInfo {
        source,
        version: info
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        created_at,
        reviewed_through,
        age_days: age,
        stale: age > stale_after_days(),
    }
}

fn active_scan_data(
    detectors: &[&dyn EngineDetector],
    scanned_at: &str,
) -> CoreResult<ActiveScanData> {
    if detectors.is_empty() {
        return Ok(ActiveScanData {
            data: None,
            warnings: Vec::new(),
            version: "bundled".to_owned(),
        });
    }
    let active = get_active_data()?;
    let info = active.info().clone();
    let data = data_info_from_info(&info, scanned_at);
    let mut warnings: Vec<String> = info
        .get("warnings")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| match item {
                    Value::String(text) => text.clone(),
                    other => crate::port::required::js_string(Some(other)),
                })
                .collect()
        })
        .unwrap_or_default();
    if data.stale {
        let value =
            serde_json::to_value(&data).map_err(|error| JsError::error(error.to_string()))?;
        warnings.push(stale_data_warning(&value)?);
    }
    Ok(ActiveScanData {
        data: Some(data),
        warnings,
        version: info
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| "bundled".to_owned()),
    })
}

/// The map of detector signatures stored on a scan manifest.
pub fn scan_detector_signatures(
    detectors: &[&dyn EngineDetector],
    data_version: &str,
) -> CoreResult<Map<String, Value>> {
    let mut signatures = Map::new();
    for detector in detectors {
        let version = detector_version(*detector)?;
        signatures.insert(
            detector.id().to_owned(),
            Value::String(format!("{version}:{data_version}")),
        );
    }
    Ok(signatures)
}

fn record_scan_manifest(
    scan_cache: &mut ScanCache,
    root: &str,
    scanned_at: &str,
    detectors: &[&dyn EngineDetector],
    data_version: &str,
) -> CoreResult<()> {
    let manifest = json!({
        "root": root,
        "scannedAt": scanned_at,
        "detectorSignatures": Value::Object(scan_detector_signatures(detectors, data_version)?),
    });
    scan_cache.set_scan_manifest(&manifest)
}

fn public_typed_finding(value: &Value) -> CoreResult<Finding> {
    let public = public_finding(value)?;
    serde_json::from_value(public)
        .map_err(|error| JsError::error(format!("invalid attributed finding: {error}")))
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

/// Adds advisory ids to raw engine findings before private cache carriers are stripped.
fn with_advisories_value(findings: &[Value], advisories: &Value) -> CoreResult<Vec<Value>> {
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

fn flatten_public_findings(analyses: &[DetectorResult]) -> CoreResult<Vec<Finding>> {
    let mut findings = Vec::new();
    for analysis in analyses {
        for value in &analysis.findings {
            findings.push(public_typed_finding(value)?);
        }
    }
    Ok(findings)
}

pub fn resolve_analyses(
    detectors: &[&dyn EngineDetector],
    analyses: &[DetectorResult],
) -> CoreResult<(Vec<Finding>, Vec<UnclassifiedReference>)> {
    let advisories = if detectors.is_empty() {
        Value::Object(Map::new())
    } else {
        advisory_ids_by_rule_id()?
    };
    let raw: Vec<Value> = analyses
        .iter()
        .flat_map(|analysis| analysis.findings.iter().cloned())
        .collect();
    let with_advisories = with_advisories_value(&raw, &advisories)?;
    let mut findings = Vec::with_capacity(with_advisories.len());
    for value in with_advisories {
        findings.push(public_typed_finding(&value)?);
    }
    let findings = sort_findings(&findings)?;
    let references: Vec<UnclassifiedReference> = analyses
        .iter()
        .flat_map(|analysis| analysis.unclassified.clone())
        .collect();
    Ok((findings, sort_references(&references)?))
}

fn analyze_repository(
    root: &str,
    detectors: &[&dyn EngineDetector],
    cache: &mut ScanCache,
    file_system: &dyn ScanFileSystem,
    data_version: &str,
    no_cache: bool,
    context: &crate::types::DetectorContext,
) -> CoreResult<(Vec<DetectorResult>, Vec<String>)> {
    let repo_files = if detectors.is_empty() {
        Vec::new()
    } else {
        list_repository_files(root, file_system, Some(&resolve_path(&cache.directory)))?
    };
    let mut reader = FileHashReader::new(root);
    let mut get_file_hash = |path: &str| reader.read_with(path, file_system);
    let mut options = DetectOptions {
        context: context.clone(),
        root: root.to_owned(),
        repo_files: repo_files.clone(),
        cache,
        file_system,
        data_version: data_version.to_owned(),
        no_cache,
        get_file_hash: &mut get_file_hash,
        file_index: None,
    };
    let analyses = detect_all(detectors, &mut options)?;
    if !no_cache && !detectors.is_empty() {
        record_scan_manifest(
            options.cache,
            root,
            context.scanned_at.as_deref().unwrap_or(""),
            detectors,
            data_version,
        )?;
    }
    Ok((analyses, repo_files))
}

/// Drops the findings repository settings rule out.
pub fn apply_repository_settings(
    root: &str,
    findings: &[Finding],
    settings: Option<&Value>,
    scanned_at: Option<&str>,
) -> CoreResult<Vec<Finding>> {
    let kube_applied = apply_kube_target(root, findings, settings)?;
    let kept = apply_self_hosted_labels(root, &kube_applied, settings)?;
    let config = match settings {
        Some(settings) if !settings.is_null() => Some(settings.clone()),
        _ => load_config(Some(root)).ok().flatten(),
    };
    let declarations: Vec<Value> = config
        .as_ref()
        .and_then(|config| config.get("support"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let scanned_at_owned = scanned_at.map(str::to_owned).unwrap_or_else(now_iso);
    let today: String = scanned_at_owned
        .encode_utf16()
        .take(10)
        .map(|unit| char::from_u32(u32::from(unit)).unwrap_or('\u{fffd}'))
        .collect();
    apply_paid_support(&kept, &declarations, &today)
}

#[allow(clippy::too_many_arguments)]
fn scan_repository_with(
    root: &str,
    detectors: &[&dyn EngineDetector],
    cache: &mut ScanCache,
    file_system: &dyn ScanFileSystem,
    no_cache: bool,
    scanned_at: Option<&str>,
    data_version: Option<&str>,
    repository_settings: Option<&Value>,
) -> CoreResult<ScanResult> {
    let resolved_root = resolve_path(root);
    let scanned_at_text = parse_scanned_at(scanned_at);
    let context = crate::types::DetectorContext {
        root: resolved_root.clone(),
        scanned_at: Some(scanned_at_text.clone()),
    };
    let active = active_scan_data(detectors, &scanned_at_text)?;
    let effective_version = data_version
        .map(str::to_owned)
        .unwrap_or_else(|| active.version.clone());
    let (analyses, repo_files) = analyze_repository(
        &resolved_root,
        detectors,
        cache,
        file_system,
        &effective_version,
        no_cache,
        &context,
    )?;
    let (findings, references) = resolve_analyses(detectors, &analyses)?;
    let findings = apply_repository_settings(
        &resolved_root,
        &findings,
        repository_settings,
        Some(&scanned_at_text),
    )?;
    let diagnostics = if detectors.is_empty() {
        vec!["No detectors are enabled.".to_owned()]
    } else {
        active.warnings
    };
    build_scan_result(&ScanReport {
        root: &resolved_root,
        scanned_at: &scanned_at_text,
        detectors,
        findings: &findings,
        references: &references,
        repo_files: &repo_files,
        file_system,
        diagnostics: &diagnostics,
        data: active.data,
    })
}

/// Runs the detectors over a repository and returns the sorted, deduplicated findings.
pub fn scan_repository(
    root: &str,
    detectors: &[&dyn EngineDetector],
    options: Option<&mut ScanOptions<'_>>,
) -> CoreResult<ScanResult> {
    let mut defaults = ScanOptions::default();
    let options = options.unwrap_or(&mut defaults);
    let file_system_ref = options.file_system;
    // ScanCache owns its filesystem; a caller-supplied one cannot be attached through the Core constructor yet.
    let custom_file_system_without_cache = options.file_system.is_some() && options.cache.is_none();
    let no_cache = no_cache_setting(options.no_cache, custom_file_system_without_cache);
    let scanned_at = options.scanned_at.clone();
    let data_version = options.data_version.clone();
    let repository_settings = options.repository_settings.clone();
    let cache_directory = options.cache_directory.clone();
    let default_file_system = NodeFileSystem;
    let file_system: &dyn ScanFileSystem = file_system_ref.unwrap_or(&default_file_system);
    let mut owned_cache;
    let cache: &mut ScanCache = match options.cache.as_deref_mut() {
        Some(cache) => cache,
        None => {
            let directory = match cache_directory {
                Some(directory) => directory,
                None => default_scan_cache_directory(Some(&process_env()))?,
            };
            owned_cache = ScanCache::new(directory);
            &mut owned_cache
        }
    };
    scan_repository_with(
        root,
        detectors,
        cache,
        file_system,
        no_cache,
        scanned_at.as_deref(),
        data_version.as_deref(),
        repository_settings.as_ref(),
    )
}

/// Runs the same detectors and cache as a full scan for consumers that only need findings.
pub fn scan_repository_findings(
    root: &str,
    detectors: &[&dyn EngineDetector],
) -> CoreResult<Vec<Finding>> {
    let active = get_active_data()?;
    active.read("registry/nodejs.json")?;
    let resolved_root = resolve_path(root);
    let default_file_system = NodeFileSystem;
    let mut owned_cache;
    let cache: &mut ScanCache = {
        let directory = default_scan_cache_directory(Some(&process_env()))?;
        owned_cache = ScanCache::new(directory);
        &mut owned_cache
    };
    let scanned_at_text = now_iso();
    let context = crate::types::DetectorContext {
        root: resolved_root.clone(),
        scanned_at: Some(scanned_at_text.clone()),
    };
    let version = active
        .info()
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("bundled")
        .to_owned();
    let no_cache = std::env::var("OFFING_NO_CACHE").as_deref() == Ok("1");
    let (analyses, _) = analyze_repository(
        &resolved_root,
        detectors,
        cache,
        &default_file_system,
        &version,
        no_cache,
        &context,
    )?;
    let findings = flatten_public_findings(&analyses)?;
    let findings = sort_findings(&findings)?;
    apply_repository_settings(&resolved_root, &findings, None, Some(&scanned_at_text))
}

/// Findings available from current detector caches without running any detector.
pub fn cached_repository_findings(
    root: &str,
    detectors: &[&dyn EngineDetector],
    cache: &mut ScanCache,
    scanned_at: &str,
    data_version: &str,
) -> CoreResult<Option<Vec<Finding>>> {
    let default_file_system = NodeFileSystem;
    let resolved_root = resolve_path(root);
    let repo_files = list_repository_files(
        &resolved_root,
        &default_file_system,
        Some(&resolve_path(&cache.directory)),
    )?;
    let mut reader = FileHashReader::new(&resolved_root);
    let mut get_file_hash = |path: &str| reader.read_with(path, &default_file_system);
    let mut options = DetectOptions {
        context: crate::types::DetectorContext {
            root: resolved_root.clone(),
            scanned_at: Some(scanned_at.to_owned()),
        },
        root: resolved_root.clone(),
        repo_files,
        cache,
        file_system: &default_file_system,
        data_version: data_version.to_owned(),
        no_cache: false,
        get_file_hash: &mut get_file_hash,
        file_index: None,
    };
    let Some(analyses) = read_current_detections(detectors, &mut options)? else {
        return Ok(None);
    };
    let findings = flatten_public_findings(&analyses)?;
    let findings = sort_findings(&findings)?;
    Ok(Some(apply_repository_settings(
        &resolved_root,
        &findings,
        None,
        None,
    )?))
}

/// Scans each path in turn; projects come back sorted by path so the output is deterministic.
pub fn scan_projects(
    paths: &[String],
    detectors: &[&dyn EngineDetector],
    options: Option<&mut ScanOptions<'_>>,
) -> CoreResult<MultiScanResult> {
    let mut defaults = ScanOptions::default();
    let options = options.unwrap_or(&mut defaults);
    let file_system_ref = options.file_system;
    // ScanCache owns its filesystem; a caller-supplied one cannot be attached through the Core constructor yet.
    let custom_file_system_without_cache = options.file_system.is_some() && options.cache.is_none();
    let no_cache = no_cache_setting(options.no_cache, custom_file_system_without_cache);
    let scanned_at = options.scanned_at.clone();
    let data_version = options.data_version.clone();
    let repository_settings = options.repository_settings.clone();
    let cache_directory = options.cache_directory.clone();
    let default_file_system = NodeFileSystem;
    let file_system: &dyn ScanFileSystem = file_system_ref.unwrap_or(&default_file_system);
    let mut owned_cache;
    let cache: &mut ScanCache = match options.cache.as_deref_mut() {
        Some(cache) => cache,
        None => {
            let directory = match cache_directory {
                Some(directory) => directory,
                None => default_scan_cache_directory(Some(&process_env()))?,
            };
            owned_cache = ScanCache::new(directory);
            &mut owned_cache
        }
    };
    let mut unique: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for path in paths {
        let resolved = resolve_path(path);
        if seen.insert(resolved.clone()) {
            unique.push(resolved);
        }
    }
    unique.sort_by(|left, right| locale_compare(left, right));
    let mut projects = Vec::new();
    let mut total_findings = 0.0;
    for path in unique {
        let result = scan_repository_with(
            &path,
            detectors,
            cache,
            file_system,
            no_cache,
            scanned_at.as_deref(),
            data_version.as_deref(),
            repository_settings.as_ref(),
        )?;
        let findings = result.findings.len() as f64;
        total_findings += findings;
        projects.push(MultiScanResultProjects {
            path,
            findings,
            result,
        });
    }
    let project_count = projects.len() as f64;
    Ok(MultiScanResult {
        schema_version: MultiScanResultSchemaVersion::OffingMultiScanV1,
        projects,
        total: MultiScanResultTotal {
            projects: project_count,
            findings: total_findings,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::forecast_version::{forecast_version, public_finding};
    use crate::port::paid_support::apply_paid_support;
    use crate::types::Severity;

    #[test]
    fn parses_javascript_integer_prefixes() {
        assert_eq!(parse_js_int("45days"), Some(45));
        assert_eq!(parse_js_int(" 10"), Some(10));
        assert_eq!(parse_js_int(" -12x"), Some(-12));
        assert_eq!(parse_js_int("+7"), Some(7));
        assert_eq!(parse_js_int("0"), Some(0));
        assert_eq!(parse_js_int("days"), None);
        assert_eq!(parse_js_int(""), None);
        assert_eq!(parse_js_int("\u{feff}5"), Some(5));
        assert_eq!(parse_js_int("\u{85}5"), None);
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
