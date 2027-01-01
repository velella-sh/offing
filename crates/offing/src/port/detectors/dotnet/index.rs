//! Port of `src/detectors/dotnet/index.ts`.

use super::msbuild_xml::js_trim;
use super::parse_global_json::parse_global_json;
use super::parse_msbuild::{MsbuildDeclarations, parse_msbuild};
use super::parse_packages_lock::parse_packages_lock;
use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, js_dirname, locale_cmp, resolve_path,
};
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceLocation, SourceUsageContract, UsageMatcher,
};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const RUNTIME_PURL: &str = "pkg:generic/dotnet";
static LITERAL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+(?:\.[0-9]+){0,3}(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
        .expect("literal version")
});
static NETCOREAPP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^netcoreapp([0-9]+)\.([0-9]+)$").expect("netcoreapp"));
static MODERN_NET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^net([0-9]+)\.([0-9]+)(?:-[a-z0-9.]+)?$").expect("modern net"));
static FRAMEWORK_4: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^net4[0-9]{1,2}(?:-[a-z0-9.]+)?$").expect("framework 4"));
static FRAMEWORK_1: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^net[1-3][0-9]?$").expect("framework 1"));

fn is_skipped_directory(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "node_modules"
            | "vendor"
            | "dist"
            | "build"
            | "bin"
            | "obj"
            | "target"
            | ".venv"
            | "venv"
            | "fixtures"
            | "__fixtures__"
            | "testdata"
    )
}

fn is_project_file(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.len() < 7 {
        return false;
    }
    let suffix = &bytes[bytes.len() - 7..];
    suffix.eq_ignore_ascii_case(b".csproj")
        || suffix.eq_ignore_ascii_case(b".fsproj")
        || suffix.eq_ignore_ascii_case(b".vbproj")
}

fn wanted_name(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "global.json" | "directory.build.props" | "directory.packages.props" | "packages.lock.json"
    ) || is_project_file(name)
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
        } else if is_file && wanted_name(&name) {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn dotnet_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

fn unclassified_target(reason: &str) -> Value {
    json!({"kind": "unclassified", "reason": reason})
}

pub fn target_version(moniker: &str) -> Value {
    let value = js_trim(moniker).to_lowercase();
    if value.contains("$(") {
        return unclassified_target(
            "the target framework is an MSBuild property, which Offing does not evaluate",
        );
    }
    if let Some(captures) = NETCOREAPP.captures(&value) {
        let major = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let minor = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        return json!({"kind": "version", "version": format!("{major}.{minor}.0")});
    }
    if let Some(captures) = MODERN_NET.captures(&value) {
        let major_text = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let major = major_text.parse::<f64>().unwrap_or(0.0);
        if major >= 5.0 {
            let minor = captures.get(2).map(|m| m.as_str()).unwrap_or("");
            return json!({"kind": "version", "version": format!("{major_text}.{minor}.0")});
        }
    }
    if value.starts_with("netstandard") {
        return json!({"kind": "ignored"});
    }
    if FRAMEWORK_4.is_match(&value) || FRAMEWORK_1.is_match(&value) {
        return unclassified_target(
            "this is .NET Framework, which follows the Windows lifecycle and is not judged",
        );
    }
    unclassified_target("this is not a .NET release moniker Offing judges")
}

fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    let name = match error.code.as_str() {
        "invalid-version" => "VersError",
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(error.code.as_str())
}

fn covers_every_version(rule: &Value) -> CoreResult<bool> {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or("");
    let parsed = velella_ebb::vers::parse_vers_lenient(vers).map_err(ebb_error)?;
    Ok(parsed.all)
}

fn contains(rule: &Value, version: &str) -> bool {
    matches!(rule_covers(rule, version), Ok(true))
}

fn decode_uri_component(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let high = char::from(bytes[index + 1]).to_digit(16)?;
            let low = char::from(bytes[index + 2]).to_digit(16)?;
            output.push((high * 16 + low) as u8);
            index += 3;
        } else {
            output.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(output).ok()
}

fn nuget_package_rules(rules: &[Value]) -> CoreResult<IndexMap<String, Vec<Value>>> {
    let mut package_rules: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        let Some(rest) = purl.strip_prefix("pkg:nuget/") else {
            continue;
        };
        let id = decode_uri_component(rest)
            .ok_or_else(|| JsError::new("URIError", "URI malformed"))?
            .to_lowercase();
        package_rules.entry(id).or_default().push(rule.clone());
    }
    Ok(package_rules)
}

fn read_utf8(file: &str) -> Option<String> {
    let bytes = std::fs::read(file).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

struct ScanState {
    findings: IndexMap<String, DetectorFinding>,
    runtime_rules: Vec<Value>,
}

impl ScanState {
    fn report(&mut self, rule: &Value, path: &str, line: f64, summary: &str) -> CoreResult<()> {
        let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        let id = format!("{rule_id}:{path}:{}", js_number(line));
        if self.findings.contains_key(&id) {
            return Ok(());
        }
        let finding = rule_finding(rule, path, line, summary)?;
        self.findings.insert(id, finding);
        Ok(())
    }

    fn judge_runtime(
        &mut self,
        version: &str,
        path: &str,
        line: f64,
        text: &str,
    ) -> CoreResult<()> {
        let rule = self
            .runtime_rules
            .iter()
            .find(|rule| contains(rule, version))
            .cloned();
        if let Some(rule) = rule {
            let summary_rule = rule.get("summary").and_then(Value::as_str).unwrap_or("");
            let summary = format!("{path} {text}. {summary_rule}");
            self.report(&rule, path, line, &summary)?;
        }
        Ok(())
    }
}

fn judge_global_json(
    path: &str,
    contents: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
    state: &mut ScanState,
) -> CoreResult<()> {
    for sdk in parse_global_json(contents)? {
        let value = sdk.get("value").and_then(Value::as_str).unwrap_or("");
        let line = sdk.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        if !LITERAL_VERSION.is_match(value) {
            unclassified.push(DetectorUnclassifiedReference {
                component: "dotnet".to_owned(),
                reference: value.to_owned(),
                reason: "the SDK version is not a version number, so Offing does not judge it"
                    .to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        }
        state.judge_runtime(value, path, line, &format!("pins .NET SDK {value}"))?;
    }
    Ok(())
}

fn judge_targets(
    path: &str,
    declarations: &MsbuildDeclarations,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
    state: &mut ScanState,
) -> CoreResult<()> {
    for target in &declarations.targets {
        let result = target_version(&target.value);
        let kind = result.get("kind").and_then(Value::as_str).unwrap_or("");
        if kind == "version" {
            let version = result.get("version").and_then(Value::as_str).unwrap_or("");
            state.judge_runtime(
                version,
                path,
                target.line as f64,
                &format!("targets {}", target.value),
            )?;
        } else if kind == "unclassified" {
            let reason = result.get("reason").and_then(Value::as_str).unwrap_or("");
            unclassified.push(DetectorUnclassifiedReference {
                component: "dotnet".to_owned(),
                reference: target.value.clone(),
                reason: reason.to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(target.line as f64),
                    column: None,
                    json_pointer: None,
                },
            });
        }
    }
    Ok(())
}

fn is_central(central_directories: &[String], path: &str) -> bool {
    let directory = js_dirname(path);
    central_directories.iter().any(|central| {
        central == "." || directory == *central || directory.starts_with(&format!("{central}/"))
    })
}

fn judge_packages(
    path: &str,
    declarations: &MsbuildDeclarations,
    central_directories: &[String],
    package_rules: &IndexMap<String, Vec<Value>>,
    state: &mut ScanState,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    for declaration in &declarations.packages {
        let Some(candidates) = package_rules.get(&declaration.name.to_lowercase()) else {
            continue;
        };
        if declaration.version.is_none() {
            if declaration.kind == "reference" && !is_central(central_directories, path) {
                unclassified.push(DetectorUnclassifiedReference {
                    component: declaration.name.clone(),
                    reference: declaration.name.clone(),
                    reason: "the reference has no version and central package management is not enabled, so Offing does not judge it".to_owned(),
                    location: SourceLocation {
                        path: path.to_owned(),
                        line: Some(declaration.line as f64),
                        column: None,
                        json_pointer: None,
                    },
                });
            }
            continue;
        }
        let version = declaration.version.as_deref().unwrap_or("");
        if !LITERAL_VERSION.is_match(version) {
            unclassified.push(DetectorUnclassifiedReference {
                component: declaration.name.clone(),
                reference: version.to_owned(),
                reason: "the version is an MSBuild property, a floating version, or a range, so Offing does not judge it".to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(declaration.line as f64),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        }
        for rule in candidates {
            if contains(rule, version) {
                let suffix = if declaration.kind == "version" {
                    " (central package version)"
                } else {
                    ""
                };
                let rule_summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                let summary = format!(
                    "{path} references {} {version}{suffix}. {rule_summary}",
                    declaration.name
                );
                state.report(rule, path, declaration.line as f64, &summary)?;
            }
        }
    }
    Ok(())
}

struct Lock {
    path: String,
    packages: Vec<Value>,
}

fn judge_locked_packages(
    locks: &[Lock],
    package_rules: &IndexMap<String, Vec<Value>>,
    state: &mut ScanState,
) -> CoreResult<()> {
    for lock in locks {
        for package in &lock.packages {
            let name = package.get("name").and_then(Value::as_str).unwrap_or("");
            let version = package.get("version").and_then(Value::as_str).unwrap_or("");
            let line = package.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            let Some(rules) = package_rules.get(&name.to_lowercase()) else {
                continue;
            };
            for rule in rules {
                if !covers_every_version(rule)? && contains(rule, version) {
                    let rule_summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
                    let summary =
                        format!("{} resolves {name} {version}. {rule_summary}", lock.path);
                    state.report(rule, &lock.path, line, &summary)?;
                }
            }
        }
    }
    Ok(())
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

fn attach_usage(
    root: &str,
    findings: &mut IndexMap<String, DetectorFinding>,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<()> {
    let mut rules_by_id: HashMap<String, Value> = HashMap::new();
    for rule in rules {
        if let Some(id) = rule.get("id").and_then(Value::as_str) {
            rules_by_id.insert(id.to_owned(), rule.clone());
        }
    }
    let mut contracts = Vec::new();
    for finding in findings.values() {
        let Some(rule) = rules_by_id.get(&finding.rule_id) else {
            continue;
        };
        let matchers = usage_matchers(rule)?;
        if matchers.is_empty() {
            continue;
        }
        contracts.push(SourceUsageContract {
            id: finding.id.clone(),
            matchers,
        });
    }
    if contracts.is_empty() {
        return Ok(());
    }
    let mut analyses = HashMap::new();
    for analysis in boundary.analyze(root, &contracts, None)? {
        analyses.insert(analysis.contract_id.clone(), analysis);
    }
    for finding in findings.values_mut() {
        if let Some(analysis) = analyses.get(&finding.id) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
    }
    Ok(())
}

struct Parsed {
    path: String,
    declarations: MsbuildDeclarations,
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let files = dotnet_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let mut runtime_rules = Vec::new();
    for rule in rules {
        if rule.get("purl").and_then(Value::as_str) == Some(RUNTIME_PURL)
            && is_component_impact_rule(rule)?
        {
            runtime_rules.push(rule.clone());
        }
    }
    let package_rules = nuget_package_rules(rules)?;
    let mut state = ScanState {
        findings: IndexMap::new(),
        runtime_rules,
    };
    let mut unclassified = Vec::new();
    let mut locks: Vec<Lock> = Vec::new();
    let mut parsed: Vec<Parsed> = Vec::new();
    for file in files {
        let Some(contents) = read_utf8(&file) else {
            continue;
        };
        let path = relative_posix(&context.root, &file)?;
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if name == "global.json" {
            judge_global_json(&path, &contents, &mut unclassified, &mut state)?;
        } else if name == "packages.lock.json" {
            locks.push(Lock {
                path,
                packages: parse_packages_lock(&contents)?,
            });
        } else {
            parsed.push(Parsed {
                path,
                declarations: parse_msbuild(&contents),
            });
        }
    }
    let central_directories: Vec<String> = parsed
        .iter()
        .filter(|file| file.declarations.central_package_management)
        .map(|file| js_dirname(&file.path))
        .collect();
    for file in &parsed {
        judge_targets(
            &file.path,
            &file.declarations,
            &mut unclassified,
            &mut state,
        )?;
        judge_packages(
            &file.path,
            &file.declarations,
            &central_directories,
            &package_rules,
            &mut state,
            &mut unclassified,
        )?;
    }
    judge_locked_packages(&locks, &package_rules, &mut state)?;
    attach_usage(&context.root, &mut state.findings, rules, boundary)?;
    let mut findings: Vec<DetectorFinding> = state.findings.into_values().collect();
    findings.sort_by(|left, right| {
        locale_cmp(&left.location.path, &right.location.path)
            .then_with(|| {
                left.location
                    .line
                    .unwrap_or(0.0)
                    .partial_cmp(&right.location.line.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| locale_cmp(&left.id, &right.id))
    });
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/dotnet.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn dotnet_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(dotnet_detector_analyze(context)?.findings)
}

pub fn dotnet_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    if dotnet_files(&context.root)?.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn dotnet_detector_inputs() -> Value {
    json!({
        "fileNames": [
            "global.json",
            "Directory.Build.props",
            "Directory.Packages.props",
            "packages.lock.json",
        ],
        "extensions": [".csproj", ".fsproj", ".vbproj"],
        "sourceExtensions": [".cs"],
    })
}

pub fn dotnet_detector_new(_load_rules: Option<&Value>) -> CoreResult<Value> {
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "dotnet",
        "inputs": dotnet_detector_inputs(),
    }))
}
