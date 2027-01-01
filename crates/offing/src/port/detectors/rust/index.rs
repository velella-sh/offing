//! Port of `src/detectors/rust/index.ts`.

use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, js_dirname, locale_cmp, resolve_path,
};
use crate::port::detectors::rust::parse_cargo_lock::parse_cargo_lock;
use crate::port::detectors::rust::parse_cargo_toml::parse_cargo_toml;
use crate::port::detectors::rust::parse_rust_toolchain::parse_rust_toolchain;
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceUsageContract,
};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SKIPPED_DIRECTORIES: [&str; 11] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".venv",
    "venv",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const TOOLCHAIN_PURL: &str = "pkg:generic/rust";
const CRATE_PURL_PREFIX: &str = "pkg:cargo/";
static RELEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^1\.([0-9]+)(?:\.([0-9]+))?$").expect("release"));

fn wanted_name(name: &str) -> bool {
    matches!(
        name,
        "Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml" | "rust-toolchain"
    )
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
        ));
    }
    entries.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    for (name, is_directory, is_file) in entries {
        if is_directory {
            if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                walk(files, &resolve_path(directory, &[&name]), depth + 1);
            }
        } else if is_file && wanted_name(&name) {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn rust_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

pub fn release_version(channel: &str) -> CoreResult<Option<String>> {
    let Some(found) = RELEASE.captures(channel) else {
        return Ok(None);
    };
    let minor = found.get(1).map(|value| value.as_str()).unwrap_or("0");
    let patch = found.get(2).map(|value| value.as_str()).unwrap_or("0");
    Ok(Some(format!("1.{minor}.{patch}")))
}

pub fn covers_every_version(rule: &Value) -> CoreResult<bool> {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or("");
    let parsed = velella_ebb::vers::parse_vers_lenient(vers)
        .map_err(|error| JsError::error(error.message))?;
    Ok(parsed.all)
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (
                char::from(bytes[index + 1]).to_digit(16),
                char::from(bytes[index + 2]).to_digit(16),
            )
        {
            out.push((high * 16 + low) as u8);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn index_crate_rules(rules: &[Value]) -> CoreResult<HashMap<String, Vec<Value>>> {
    let mut by_crate: HashMap<String, Vec<Value>> = HashMap::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Some(rest) = purl.strip_prefix(CRATE_PURL_PREFIX) else {
            continue;
        };
        let name = percent_decode(rest);
        by_crate.entry(name).or_default().push(rule.clone());
    }
    Ok(by_crate)
}

pub fn abandoned_summary(path: &str, dependency: &Value, rule: &Value) -> String {
    let crate_name = dependency
        .get("crate")
        .and_then(Value::as_str)
        .unwrap_or("");
    let name = dependency.get("name").and_then(Value::as_str).unwrap_or("");
    let value = dependency
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let section = dependency
        .get("section")
        .and_then(Value::as_str)
        .unwrap_or("");
    let alias = if name != crate_name {
        format!(" (as {name})")
    } else {
        String::new()
    };
    let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
    format!("{path} declares {crate_name} {value}{alias} in {section}. {summary}")
}

struct ManifestRecord {
    directory: String,
    dependencies: Vec<Value>,
}

struct LockRecord {
    directory: String,
    path: String,
    packages: Vec<Value>,
}

struct AbandonedFinding {
    rule: Value,
    path: String,
    line: f64,
    summary: String,
}

#[derive(Default)]
struct ScanState {
    findings: Vec<DetectorFinding>,
    unclassified: Vec<DetectorUnclassifiedReference>,
    abandoned: Vec<AbandonedFinding>,
    manifests: Vec<ManifestRecord>,
    locks: Vec<LockRecord>,
}

fn push_finding(
    findings: &mut Vec<DetectorFinding>,
    rule: &Value,
    path: &str,
    line: f64,
    summary: &str,
) -> CoreResult<DetectorFinding> {
    let finding = rule_finding(rule, path, line, summary)?;
    findings.push(finding.clone());
    Ok(finding)
}

fn scan_manifest(
    state: &mut ScanState,
    crate_rules: &HashMap<String, Vec<Value>>,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    let dependencies: Vec<Value> = parse_cargo_toml(contents)?
        .into_iter()
        .filter(|declaration| declaration.get("kind").and_then(Value::as_str) == Some("dependency"))
        .collect();
    state.manifests.push(ManifestRecord {
        directory: js_dirname(path),
        dependencies: dependencies.clone(),
    });
    for dependency in &dependencies {
        let Some(crate_name) = dependency.get("crate").and_then(Value::as_str) else {
            continue;
        };
        for rule in crate_rules
            .get(crate_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            if covers_every_version(rule)? {
                state.abandoned.push(AbandonedFinding {
                    rule: rule.clone(),
                    path: path.to_owned(),
                    line: dependency
                        .get("line")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0),
                    summary: abandoned_summary(path, dependency, rule),
                });
            }
        }
    }
    Ok(())
}

fn scan_toolchain(
    state: &mut ScanState,
    toolchain_rules: &[Value],
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    for declaration in parse_rust_toolchain(contents)? {
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if value == "stable" {
            continue;
        }
        let Some(version) = release_version(value)? else {
            state.unclassified.push(DetectorUnclassifiedReference {
                component: "rust".to_owned(),
                reference: value.to_owned(),
                reason: "the channel is not an exact release, so Offing does not judge it"
                    .to_owned(),
                location: crate::types::SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        };
        for rule in toolchain_rules {
            if rule_covers(rule, &version)? {
                let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                push_finding(
                    &mut state.findings,
                    rule,
                    path,
                    line,
                    &format!("{path} pins Rust {value}. {summary}"),
                )?;
                break;
            }
        }
    }
    Ok(())
}

fn scan_file(
    state: &mut ScanState,
    crate_rules: &HashMap<String, Vec<Value>>,
    toolchain_rules: &[Value],
    name: &str,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    if name == "Cargo.toml" {
        scan_manifest(state, crate_rules, path, contents)?;
    } else if name == "Cargo.lock" {
        state.locks.push(LockRecord {
            directory: js_dirname(path),
            path: path.to_owned(),
            packages: parse_cargo_lock(contents)?,
        });
    } else {
        scan_toolchain(state, toolchain_rules, path, contents)?;
    }
    Ok(())
}

fn declared_crates(manifests: &[ManifestRecord], lock_directory: &str) -> HashSet<String> {
    let mut declared = HashSet::new();
    for manifest in manifests {
        if lock_directory == "."
            || manifest.directory == lock_directory
            || manifest
                .directory
                .starts_with(&format!("{lock_directory}/"))
        {
            for dependency in &manifest.dependencies {
                if let Some(name) = dependency.get("crate").and_then(Value::as_str) {
                    declared.insert(name.to_owned());
                }
            }
        }
    }
    declared
}

fn report_yanked(
    state: &mut ScanState,
    crate_rules: &HashMap<String, Vec<Value>>,
) -> CoreResult<()> {
    let locks: Vec<(String, String, Vec<Value>)> = state
        .locks
        .iter()
        .map(|lock| {
            (
                lock.directory.clone(),
                lock.path.clone(),
                lock.packages.clone(),
            )
        })
        .collect();
    for (directory, path, packages) in locks {
        let declared = declared_crates(&state.manifests, &directory);
        for package in packages {
            let Some(crate_name) = package.get("crate").and_then(Value::as_str) else {
                continue;
            };
            if !declared.contains(crate_name) {
                continue;
            }
            let value = package.get("value").and_then(Value::as_str).unwrap_or("");
            let line = package.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            for rule in crate_rules
                .get(crate_name)
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                if !covers_every_version(rule)?
                    && rule.get("event").and_then(Value::as_str) == Some("removed")
                    && rule_covers(rule, value)?
                {
                    let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                    push_finding(
                        &mut state.findings,
                        rule,
                        &path,
                        line,
                        &format!(
                            "{path} resolves {crate_name} {value}, which is yanked. {summary}"
                        ),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn usage_matchers(rule: &Value) -> CoreResult<Vec<crate::types::UsageMatcher>> {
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

fn report_abandoned(
    root: &str,
    state: &mut ScanState,
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<()> {
    let with_usage: Vec<usize> = state
        .abandoned
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            item.rule
                .get("usage")
                .and_then(Value::as_array)
                .is_some_and(|usage| !usage.is_empty())
        })
        .map(|(index, _)| index)
        .collect();
    let mut analyses = HashMap::new();
    if !with_usage.is_empty() {
        let contracts: Vec<SourceUsageContract> = with_usage
            .iter()
            .map(|index| {
                let item = &state.abandoned[*index];
                let id = format!(
                    "{}:{}:{}",
                    item.rule.get("id").and_then(Value::as_str).unwrap_or(""),
                    item.path,
                    crate::port::required::js_number(item.line)
                );
                Ok(SourceUsageContract {
                    id,
                    matchers: usage_matchers(&item.rule)?,
                })
            })
            .collect::<CoreResult<Vec<_>>>()?;
        let result = boundary.analyze(root, &contracts, None)?;
        for analysis in result {
            analyses.insert(analysis.contract_id.clone(), analysis);
        }
    }
    let abandoned = std::mem::take(&mut state.abandoned);
    for item in abandoned {
        let mut finding = push_finding(
            &mut state.findings,
            &item.rule,
            &item.path,
            item.line,
            &item.summary,
        )?;
        let key = format!(
            "{}:{}:{}",
            item.rule.get("id").and_then(Value::as_str).unwrap_or(""),
            item.path,
            crate::port::required::js_number(item.line)
        );
        if let Some(analysis) = analyses.get(&key) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
        if let Some(last) = state.findings.last_mut() {
            *last = finding;
        }
    }
    Ok(())
}

pub fn compare_findings(left: &DetectorFinding, right: &DetectorFinding) -> CoreResult<f64> {
    let path = locale_cmp(&left.location.path, &right.location.path);
    if path != std::cmp::Ordering::Equal {
        return Ok(if path.is_lt() { -1.0 } else { 1.0 });
    }
    let line = left.location.line.unwrap_or(0.0) - right.location.line.unwrap_or(0.0);
    if line != 0.0 {
        return Ok(line);
    }
    let id = locale_cmp(&left.id, &right.id);
    Ok(if id.is_lt() {
        -1.0
    } else if id.is_gt() {
        1.0
    } else {
        0.0
    })
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let files = rust_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let toolchain_rules: Vec<Value> = rules
        .iter()
        .filter(|rule| rule.get("purl").and_then(Value::as_str) == Some(TOOLCHAIN_PURL))
        .cloned()
        .collect();
    let crate_rules = index_crate_rules(rules)?;
    let mut state = ScanState::default();
    for file in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let path = relative_posix(&context.root, &file)?;
        scan_file(
            &mut state,
            &crate_rules,
            &toolchain_rules,
            &name,
            &path,
            &contents,
        )?;
    }
    report_yanked(&mut state, &crate_rules)?;
    report_abandoned(&context.root, &mut state, boundary)?;
    state.findings.sort_by(|left, right| {
        compare_findings(left, right)
            .unwrap_or(0.0)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(DetectorAnalysis {
        findings: state.findings,
        unclassified: state.unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/rust.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn rust_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(rust_detector_analyze(context)?.findings)
}

pub fn rust_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn rust_detector_new(load_rules: Option<&Value>) -> CoreResult<Value> {
    let _ = load_rules;
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "rust",
        "inputs": {
            "fileNames": ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rust-toolchain"],
            "sourceExtensions": [".rs"],
        }
    }))
}

pub fn rust_detector_inputs() -> Value {
    json!({
        "fileNames": ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rust-toolchain"],
        "sourceExtensions": [".rs"],
    })
}
