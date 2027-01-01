//! Port of `src/detectors/dart/index.ts`.

use crate::port::collation::locale_compare;
use crate::port::detectors::dart::parse_dart_constraint::allowed_dart_lines;
use crate::port::detectors::dart::parse_fvm::{parse_fvm_config_json, parse_fvmrc};
use crate::port::detectors::dart::parse_pubspec::parse_pubspec;
use crate::port::detectors::dart::parse_pubspec_lock::parse_pubspec_lock;
use crate::port::detectors::special_support::{
    DeferredSpecialUsage, SpecialUsageBoundary, unclassified_reference,
};
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, SourceUsageAnalysis, SourceUsageContract,
};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::path::Path;
use std::sync::LazyLock;
use velella_ebb::purl::purl_identity;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SKIPPED_DIRECTORIES: [&str; 12] = [
    ".git",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    ".venv",
    "venv",
    ".dart_tool",
    "fixtures",
    "__fixtures__",
    "testdata",
];
const DART_FILES: [&str; 3] = ["pubspec.yaml", "pubspec.lock", ".fvmrc"];
const FVM_CONFIG_FILE: &str = "fvm_config.json";
const DART_PURL: &str = "pkg:generic/dart";
const FLUTTER_PURL: &str = "pkg:generic/flutter";

static EXACT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
        .expect("exact version")
});

fn dart_files(root: &str) -> Vec<String> {
    fn walk(directory: &Path, depth: usize, files: &mut Vec<String>) {
        if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
            return;
        }
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        let mut entries: Vec<(String, std::path::PathBuf, std::fs::FileType)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let file_type = entry.file_type().ok()?;
                Some((name, entry.path(), file_type))
            })
            .collect();
        entries.sort_by(|left, right| locale_compare(&left.0, &right.0));
        for (name, path, file_type) in entries {
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                    walk(&path, depth + 1, files);
                }
            } else if file_type.is_file()
                && (DART_FILES.contains(&name.as_str())
                    || (name == FVM_CONFIG_FILE
                        && directory.file_name().and_then(|n| n.to_str()) == Some(".fvm")))
            {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }
    let mut files = Vec::new();
    walk(Path::new(root), 0, &mut files);
    files
}

pub fn dart_files_typed(root: &str) -> Vec<String> {
    dart_files(root)
}

pub fn package_purl(name: &str) -> String {
    format!("pkg:pub/{name}")
}

pub fn rules_by_purl(rules: &[Value]) -> CoreResult<Value> {
    let mut map = Map::new();
    for rule in rules {
        let Some(purl) = rule.get("purl").and_then(Value::as_str) else {
            continue;
        };
        let Ok(key) = purl_identity(purl) else {
            continue;
        };
        let entry = map.entry(key).or_insert_with(|| Value::Array(Vec::new()));
        if let Value::Array(items) = entry {
            items.push(rule.clone());
        }
    }
    Ok(Value::Object(map))
}

pub fn first_matching_rule(rules: &[Value], version: &str) -> Option<Value> {
    for rule in rules {
        match rule_covers(rule, version) {
            Ok(true) => return Some(rule.clone()),
            _ => continue,
        }
    }
    None
}

pub fn covers_every_version(rule: &Value) -> bool {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or("");
    velella_ebb::vers::parse_vers_lenient(vers).is_ok_and(|parsed| parsed.all)
}

pub fn end_of_life_ceiling(runtime_rules: &[Value], constraint: &str) -> CoreResult<Option<Value>> {
    let Some(lines) = allowed_dart_lines(constraint)? else {
        return Ok(None);
    };
    let mut matched = Vec::new();
    for line in &lines {
        let rule = first_matching_rule(runtime_rules, &format!("{line}.0"));
        if rule.is_none() {
            return Ok(None);
        }
        matched.push(rule);
    }
    Ok(matched.into_iter().rev().find_map(|rule| rule))
}

pub fn rule_for_declared(
    rules: &[Value],
    value: &str,
    sdk_constraint: bool,
) -> CoreResult<Option<Value>> {
    if EXACT_VERSION.is_match(value) {
        return Ok(first_matching_rule(rules, value));
    }
    if sdk_constraint && let Some(rule) = end_of_life_ceiling(rules, value)? {
        return Ok(Some(rule));
    }
    Ok(rules
        .iter()
        .find(|rule| covers_every_version(rule))
        .cloned())
}

pub fn read_manifest(file: &str) -> Option<String> {
    std::fs::read(file)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

fn report_fvm_pin(
    path: &str,
    name: &str,
    contents: &str,
    by_purl: &Map<String, Value>,
    report: &mut dyn FnMut(&Value, &str, f64, &str) -> CoreResult<()>,
) -> CoreResult<()> {
    let declarations = if name == ".fvmrc" {
        parse_fvmrc(contents)?
    } else {
        parse_fvm_config_json(contents)?
    };
    let empty = Vec::new();
    let rules = by_purl
        .get(FLUTTER_PURL)
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    for declaration in declarations {
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if let Some(rule) = first_matching_rule(rules, value) {
            let summary = format!(
                "{path} pins Flutter {value}. {}",
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            report(&rule, path, line, &summary)?;
        }
    }
    Ok(())
}

fn report_declaration(
    declaration: &Value,
    path: &str,
    by_purl: &Map<String, Value>,
    report: &mut dyn FnMut(&Value, &str, f64, &str) -> CoreResult<()>,
) -> CoreResult<()> {
    let kind = declaration
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("");
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let line = declaration
        .get("line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let name = declaration
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("");
    if kind == "pub-package" || kind == "pub-dependency" {
        let purl = package_purl(name);
        let empty = Vec::new();
        let rules = by_purl
            .get(&purl)
            .and_then(Value::as_array)
            .unwrap_or(&empty);
        let rule = if kind == "pub-package" {
            first_matching_rule(rules, value)
        } else {
            rule_for_declared(rules, value, false)?
        };
        if let Some(rule) = rule {
            let summary = if kind == "pub-package" {
                format!(
                    "{path} resolves {name} {value}. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                )
            } else {
                format!(
                    "{path} depends on {name} {value}. {}",
                    rule.get("summary").and_then(Value::as_str).unwrap_or("")
                )
            };
            report(&rule, path, line, &summary)?;
        }
        return Ok(());
    }
    let (sdk, purl) = if kind == "dart-sdk" {
        ("Dart", DART_PURL)
    } else {
        ("Flutter", FLUTTER_PURL)
    };
    let empty = Vec::new();
    let rules = by_purl
        .get(purl)
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    if let Some(rule) = rule_for_declared(rules, value, kind == "dart-sdk")? {
        let summary = format!(
            "{path} declares {sdk} SDK {value}. {}",
            rule.get("summary").and_then(Value::as_str).unwrap_or("")
        );
        report(&rule, path, line, &summary)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_usage(
    context: &DetectorContext,
    findings: &mut [DetectorFinding],
    usage_contracts: &[(String, Value)],
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<Vec<crate::types::DetectorUnclassifiedReference>> {
    let mut unclassified = Vec::new();
    if usage_contracts.is_empty() {
        return Ok(unclassified);
    }
    let contracts: Vec<SourceUsageContract> = usage_contracts
        .iter()
        .map(|(id, rule)| {
            serde_json::from_value(json!({
                "id": id,
                "matchers": rule.get("usage").cloned().unwrap_or_else(|| json!([])),
            }))
            .map_err(|error| JsError::error(error.to_string()))
        })
        .collect::<Result<_, _>>()?;
    let analyses: std::collections::HashMap<String, SourceUsageAnalysis> = boundary
        .analyze(&context.root, &contracts, None)?
        .into_iter()
        .map(|analysis: SourceUsageAnalysis| (analysis.contract_id.clone(), analysis))
        .collect();
    for finding in findings.iter_mut() {
        if let Some(analysis) = analyses.get(&finding.id) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
    }
    for reference in boundary.find_dart_dynamic_references(&context.root)? {
        unclassified.push(unclassified_reference("dart", &reference));
    }
    Ok(unclassified)
}

fn analyze_files_with_rules_and_usage(
    context: &DetectorContext,
    files: Vec<String>,
    rules: &[Value],
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let by_purl = match rules_by_purl(rules)? {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    let mut findings = Vec::new();
    let mut usage_contracts: Vec<(String, Value)> = Vec::new();
    for file in files {
        let Some(contents) = read_manifest(&file) else {
            continue;
        };
        let path = relative_posix(&context.root, &file)?;
        let name = Path::new(&file)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let mut report =
            |rule: &Value, report_path: &str, line: f64, summary: &str| -> CoreResult<()> {
                let finding = rule_finding(rule, report_path, line, summary)?;
                let usage_len = rule
                    .get("usage")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0);
                if usage_len > 0 {
                    usage_contracts.push((finding.id.clone(), rule.clone()));
                }
                findings.push(finding);
                Ok(())
            };
        if name == ".fvmrc" || name == FVM_CONFIG_FILE {
            report_fvm_pin(&path, name, &contents, &by_purl, &mut report)?;
            continue;
        }
        let declarations = if name == "pubspec.lock" {
            parse_pubspec_lock(&contents)?
        } else {
            parse_pubspec(&contents)?
        };
        for declaration in declarations {
            report_declaration(&declaration, &path, &by_purl, &mut report)?;
        }
    }
    let unclassified = apply_usage(context, &mut findings, &usage_contracts, boundary)?;
    sort_findings(&mut findings)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn analyze_with_rules_and_usage(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SpecialUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    analyze_files_with_rules_and_usage(context, dart_files(&context.root), rules, boundary)
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    analyze_with_rules_and_usage(context, rules, &DeferredSpecialUsage)
}

pub fn analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let files = dart_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let data = load_data_file("registry/dart.json")?;
    let rules = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    analyze_files_with_rules_and_usage(context, files, &rules, &DeferredSpecialUsage)
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(analyze(context)?.findings)
}
