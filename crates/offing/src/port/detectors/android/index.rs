//! Port of `src/detectors/android/index.ts`.

use super::gradle_scan::MAXIMUM_INPUT_BYTES;
use super::parse_build_gradle::parse_android_build_gradle;
use super::parse_libs_versions_toml::parse_android_libs_versions_toml;
use super::parse_settings_gradle::parse_android_settings_gradle;
use crate::port::detectors::java::parse_gradle::parse_gradle;
use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, locale_cmp, resolve_path,
};
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceLocation, SourceUsageContract, UsageMatcher,
};
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::HashMap;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 2000;
const SKIPPED_DIRECTORIES: [&str; 11] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".gradle",
    ".venv",
    "venv",
    "fixtures",
    "__fixtures__",
];
const SKIPPED_LAST: &str = "testdata";
const CATALOG_FILE: &str = "libs.versions.toml";

fn is_skipped_directory(name: &str) -> bool {
    SKIPPED_DIRECTORIES.contains(&name) || name == SKIPPED_LAST
}

fn is_build_file(name: &str) -> bool {
    matches!(name, "build.gradle" | "build.gradle.kts")
}

fn is_settings_file(name: &str) -> bool {
    matches!(name, "settings.gradle" | "settings.gradle.kts")
}

fn purl_error(error: velella_ebb::errors::EbbError) -> JsError {
    let name = match error.code.as_str() {
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(error.code.as_str())
}

fn format_purl(purl: velella_ebb::purl::PackageUrl) -> CoreResult<String> {
    velella_ebb::purl::format_purl(&purl).map_err(purl_error)
}

pub fn android_generic(name: &str) -> CoreResult<String> {
    format_purl(velella_ebb::purl::PackageUrl {
        kind: "generic".to_owned(),
        namespace: Some("android".to_owned()),
        name: name.to_owned(),
        ..Default::default()
    })
}

fn maven_purl(group: &str, artifact: &str) -> CoreResult<String> {
    format_purl(velella_ebb::purl::PackageUrl {
        kind: "maven".to_owned(),
        namespace: Some(group.to_owned()),
        name: artifact.to_owned(),
        ..Default::default()
    })
}

fn sdk_purl(kind: &str) -> CoreResult<String> {
    android_generic(kind)
}

fn settings_purl(kind: &str) -> CoreResult<String> {
    match kind {
        "agp" => android_generic("agp"),
        "kotlin-android" => android_generic("kotlin-android"),
        _ => android_generic(kind),
    }
}

fn catalog_purl(kind: &str) -> CoreResult<String> {
    match kind {
        "agp" => android_generic("agp"),
        "kotlin" => android_generic("kotlin"),
        _ => android_generic(kind),
    }
}

fn walk(files: &mut Vec<String>, directory: &str, depth: usize) {
    if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
        return;
    }
    let Ok(read) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            file_type.is_dir(),
            file_type.is_file(),
            file_type.is_symlink(),
        ));
    }
    entries.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    for (name, is_directory, is_file, is_symlink) in entries {
        if is_symlink {
            continue;
        }
        if is_directory {
            if !is_skipped_directory(&name) {
                walk(files, &resolve_path(directory, &[&name]), depth + 1);
            }
        } else if is_file
            && (is_build_file(&name) || is_settings_file(&name) || name == CATALOG_FILE)
        {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn android_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

fn rules_by_purl(rules: &[Value]) -> IndexMap<String, Vec<Value>> {
    let mut grouped: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        let Ok(key) = velella_ebb::purl::purl_identity(purl) else {
            continue;
        };
        grouped.entry(key).or_default().push(rule.clone());
    }
    grouped
}

pub fn first_matching_rule(rules: &[Value], version: &str) -> CoreResult<Option<Value>> {
    for rule in rules {
        match rule_covers(rule, version) {
            Ok(true) => return Ok(Some(rule.clone())),
            _ => continue,
        }
    }
    Ok(None)
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: String,
    pub line: f64,
    pub purl: String,
    pub version: String,
    pub subject: String,
}

fn field_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn field_line(value: &Value) -> f64 {
    value.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn candidates_from_build_gradle(path: &str, contents: &str) -> CoreResult<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for declaration in parse_android_build_gradle(contents) {
        let kind = field_str(&declaration, "kind");
        let value = field_str(&declaration, "value");
        let line = field_line(&declaration);
        candidates.push(Candidate {
            path: path.to_owned(),
            line,
            purl: sdk_purl(kind)?,
            version: value.to_owned(),
            subject: format!("{kind} {value}"),
        });
    }
    for declaration in parse_gradle(contents, None) {
        if field_str(&declaration, "kind") != "dependency" {
            continue;
        }
        let group = field_str(&declaration, "group");
        let artifact = field_str(&declaration, "artifact");
        let version = field_str(&declaration, "version");
        let line = field_line(&declaration);
        let Ok(purl) = maven_purl(group, artifact) else {
            continue;
        };
        candidates.push(Candidate {
            path: path.to_owned(),
            line,
            purl,
            version: version.to_owned(),
            subject: format!("{group}:{artifact}:{version}"),
        });
    }
    Ok(candidates)
}

pub fn candidates_from_settings_gradle(path: &str, contents: &str) -> CoreResult<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for declaration in parse_android_settings_gradle(contents) {
        let kind = field_str(&declaration, "kind");
        let value = field_str(&declaration, "value");
        let line = field_line(&declaration);
        let subject = if kind == "agp" {
            format!("Android Gradle Plugin {value}")
        } else {
            format!("Kotlin Android plugin {value}")
        };
        candidates.push(Candidate {
            path: path.to_owned(),
            line,
            purl: settings_purl(kind)?,
            version: value.to_owned(),
            subject,
        });
    }
    Ok(candidates)
}

pub fn candidates_from_version_catalog(path: &str, contents: &str) -> CoreResult<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for declaration in parse_android_libs_versions_toml(contents) {
        let kind = field_str(&declaration, "kind");
        let value = field_str(&declaration, "value");
        let line = field_line(&declaration);
        let subject = if kind == "agp" {
            format!("version catalog agp {value}")
        } else {
            format!("version catalog kotlin {value}")
        };
        candidates.push(Candidate {
            path: path.to_owned(),
            line,
            purl: catalog_purl(kind)?,
            version: value.to_owned(),
            subject,
        });
    }
    Ok(candidates)
}

pub fn candidates_from_file(path: &str, name: &str, contents: &str) -> CoreResult<Vec<Candidate>> {
    if is_build_file(name) {
        return candidates_from_build_gradle(path, contents);
    }
    if is_settings_file(name) {
        return candidates_from_settings_gradle(path, contents);
    }
    if name == CATALOG_FILE {
        return candidates_from_version_catalog(path, contents);
    }
    Ok(Vec::new())
}

pub fn collect_candidates(root: &str) -> CoreResult<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for file in android_files(root)? {
        let Ok(metadata) = std::fs::metadata(&file) else {
            continue;
        };
        if metadata.len() > MAXIMUM_INPUT_BYTES as u64 {
            continue;
        }
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let path = relative_posix(root, &file)?;
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        candidates.extend(candidates_from_file(&path, &name, &contents)?);
    }
    Ok(candidates)
}

struct Matched {
    findings: Vec<DetectorFinding>,
    unclassified: Vec<DetectorUnclassifiedReference>,
    with_usage: Vec<(String, Value)>,
}

fn match_candidates(
    candidates: &[Candidate],
    by_purl: &IndexMap<String, Vec<Value>>,
) -> CoreResult<Matched> {
    let mut findings = Vec::new();
    let mut unclassified = Vec::new();
    let mut with_usage = Vec::new();
    let agp_purl = android_generic("agp")?;
    for candidate in candidates {
        let purl_rules = by_purl
            .get(&candidate.purl)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if candidate.purl == agp_purl && purl_rules.is_empty() {
            unclassified.push(DetectorUnclassifiedReference {
                component: agp_purl.clone(),
                reference: candidate.version.clone(),
                reason: "no-data: Ebb has no lifecycle rule for Android Gradle Plugin".to_owned(),
                location: SourceLocation {
                    path: candidate.path.clone(),
                    line: Some(candidate.line),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        }
        let Some(rule) = first_matching_rule(purl_rules, &candidate.version)? else {
            continue;
        };
        let rule_id = field_str(&rule, "id");
        let id = format!("{rule_id}:{}:{}", candidate.path, js_number(candidate.line));
        let summary_rule = field_str(&rule, "summary");
        let summary = format!(
            "{} declares {}. {summary_rule}",
            candidate.path, candidate.subject
        );
        let finding = rule_finding(&rule, &candidate.path, candidate.line, &summary)?;
        if rule
            .get("usage")
            .and_then(Value::as_array)
            .is_some_and(|usage| !usage.is_empty())
        {
            with_usage.push((id, rule.clone()));
        }
        findings.push(finding);
    }
    Ok(Matched {
        findings,
        unclassified,
        with_usage,
    })
}

fn usage_matchers(rule: &Value) -> CoreResult<Vec<UsageMatcher>> {
    let Some(usage) = rule.get("usage").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    usage
        .iter()
        .cloned()
        .map(|value| {
            serde_json::from_value(value).map_err(|error| JsError::error(error.to_string()))
        })
        .collect()
}

fn attach_source_usage(
    root: &str,
    findings: &mut [DetectorFinding],
    with_usage: &[(String, Value)],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<()> {
    if with_usage.is_empty() {
        return Ok(());
    }
    let contracts = with_usage
        .iter()
        .map(|(id, rule)| {
            Ok(SourceUsageContract {
                id: id.clone(),
                matchers: usage_matchers(rule)?,
            })
        })
        .collect::<CoreResult<Vec<_>>>()?;
    let mut analyses = HashMap::new();
    for analysis in boundary.analyze(root, &contracts, None)? {
        analyses.insert(analysis.contract_id.clone(), analysis);
    }
    for finding in findings {
        if let Some(analysis) = analyses.get(&finding.id) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
    }
    Ok(())
}

fn sort_findings(findings: &mut [DetectorFinding]) {
    findings.sort_by(|left, right| {
        left.location
            .path
            .encode_utf16()
            .cmp(right.location.path.encode_utf16())
            .then_with(|| {
                left.location
                    .line
                    .unwrap_or(0.0)
                    .partial_cmp(&right.location.line.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| locale_cmp(&left.id, &right.id))
    });
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let candidates = collect_candidates(&context.root)?;
    if candidates.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let by_purl = rules_by_purl(rules);
    let mut matched = match_candidates(&candidates, &by_purl)?;
    attach_source_usage(
        &context.root,
        &mut matched.findings,
        &matched.with_usage,
        boundary,
    )?;
    sort_findings(&mut matched.findings);
    Ok(DetectorAnalysis {
        findings: matched.findings,
        unclassified: matched.unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/android.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn android_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(android_detector_analyze(context)?.findings)
}

pub fn android_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    if collect_candidates(&context.root)?.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn android_detector_inputs() -> Value {
    json!({
        "fileNames": [
            "build.gradle",
            "build.gradle.kts",
            "settings.gradle",
            "settings.gradle.kts",
            "libs.versions.toml",
        ],
        "sourceExtensions": [".java", ".kt"],
    })
}

pub fn android_detector_new(_load_rules: Option<&Value>) -> CoreResult<Value> {
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "android",
        "inputs": android_detector_inputs(),
    }))
}
