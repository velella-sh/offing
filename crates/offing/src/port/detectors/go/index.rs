//! Port of `src/detectors/go/index.ts`.

use crate::port::detectors::go::parse_go_mod::parse_go_mod;
use crate::port::detectors::go::parse_go_work::parse_go_work;
use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, locale_cmp, resolve_path,
};
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference, Severity,
    SourceUsageContract,
};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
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
const RUNTIME_PURL: &str = "pkg:generic/golang";
static NORMALIZE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:go)?([0-9]+)\.([0-9]+)(?:\.([0-9]+))?(?:rc[0-9]+)?$").expect("go version")
});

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
        } else if is_file && (name == "go.mod" || name == "go.work") {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn go_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

pub fn normalize_version(value: &str) -> CoreResult<Option<String>> {
    let Some(found) = NORMALIZE.captures(value) else {
        return Ok(None);
    };
    let major = found.get(1).map(|m| m.as_str()).unwrap_or("0");
    let minor = found.get(2).map(|m| m.as_str()).unwrap_or("0");
    let patch = found.get(3).map(|m| m.as_str()).unwrap_or("0");
    Ok(Some(format!("{major}.{minor}.{patch}")))
}

fn is_source_usage_rule(rule: &Value) -> bool {
    let scope = rule
        .get("usageScope")
        .and_then(Value::as_str)
        .or_else(|| rule.pointer("/x-usage/scope").and_then(Value::as_str));
    scope == Some("source")
}

struct MatchedModule {
    rule: Value,
    path: String,
    line: f64,
    summary: String,
}

struct Judged {
    findings: Vec<DetectorFinding>,
    matched: Vec<MatchedModule>,
    unclassified: Vec<DetectorUnclassifiedReference>,
}

fn judge_declarations(
    path: &str,
    declarations: &[Value],
    module_rules: &[Value],
    runtime_rules: &[Value],
) -> CoreResult<Judged> {
    let mut findings = Vec::new();
    let mut matched = Vec::new();
    let mut unclassified = Vec::new();
    for declaration in declarations {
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
        if kind == "require" {
            let module = declaration
                .get("module")
                .and_then(Value::as_str)
                .unwrap_or("");
            if let Some(rule) = match_module(module_rules, module, value)? {
                let rule_summary = rule
                    .get("summary")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                matched.push(MatchedModule {
                    rule,
                    path: path.to_owned(),
                    line,
                    summary: format!("{path} requires {module} {value}. {rule_summary}"),
                });
            }
            continue;
        }
        let Some(version) = normalize_version(value)? else {
            unclassified.push(DetectorUnclassifiedReference {
                component: "golang".to_owned(),
                reference: value.to_owned(),
                reason: "the version is not a Go release number".to_owned(),
                location: crate::types::SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: None,
                    json_pointer: None,
                },
            });
            continue;
        };
        let mut found = None;
        for rule in runtime_rules {
            if rule_covers(rule, &version)? {
                found = Some(rule.clone());
                break;
            }
        }
        let Some(rule) = found else {
            continue;
        };
        let what = if kind == "toolchain" {
            "toolchain"
        } else {
            "go directive"
        };
        let short: Vec<&str> = version.split('.').take(2).collect();
        let summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        let mut finding = rule_finding(
            &rule,
            path,
            line,
            &format!(
                "{path} {what} {value} is on Go {}. {summary}",
                short.join(".")
            ),
        )?;
        if kind == "go" {
            finding.severity = Severity::Medium;
        }
        findings.push(finding);
    }
    Ok(Judged {
        findings,
        matched,
        unclassified,
    })
}

pub fn match_module(rules: &[Value], module: &str, version: &str) -> CoreResult<Option<Value>> {
    let plain = version
        .strip_prefix('v')
        .unwrap_or(version)
        .strip_suffix("+incompatible")
        .unwrap_or_else(|| version.strip_prefix('v').unwrap_or(version));
    let purl = format!("pkg:golang/{module}");
    for rule in rules {
        if rule.get("purl").and_then(Value::as_str) != Some(purl.as_str()) {
            continue;
        }
        match rule_covers(rule, plain) {
            Ok(true) => return Ok(Some(rule.clone())),
            Ok(false) => continue,
            Err(_) => return Ok(None),
        }
    }
    Ok(None)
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

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let files = go_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let all_rules: Vec<Value> = rules
        .iter()
        .filter(|rule| !is_source_usage_rule(rule))
        .cloned()
        .collect();
    let runtime_rules: Vec<Value> = all_rules
        .iter()
        .filter(|rule| rule.get("purl").and_then(Value::as_str) == Some(RUNTIME_PURL))
        .cloned()
        .collect();
    let module_rules: Vec<Value> = all_rules
        .iter()
        .filter(|rule| {
            rule.get("purl")
                .and_then(Value::as_str)
                .is_some_and(|purl| purl.starts_with("pkg:golang/"))
        })
        .cloned()
        .collect();
    let mut matched_modules: Vec<MatchedModule> = Vec::new();
    let mut findings = Vec::new();
    let mut unclassified = Vec::new();
    for file in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let declarations = if name == "go.work" {
            parse_go_work(&contents)?
        } else {
            parse_go_mod(&contents)?
        };
        let path = relative_posix(&context.root, &file)?;
        let result = judge_declarations(&path, &declarations, &module_rules, &runtime_rules)?;
        findings.extend(result.findings);
        matched_modules.extend(result.matched);
        unclassified.extend(result.unclassified);
    }
    let with_usage: Vec<&MatchedModule> = matched_modules
        .iter()
        .filter(|item| {
            item.rule
                .get("usage")
                .and_then(Value::as_array)
                .is_some_and(|usage| !usage.is_empty())
        })
        .collect();
    let mut analyses = HashMap::new();
    if !with_usage.is_empty() {
        let contracts = with_usage
            .iter()
            .map(|item| {
                Ok(SourceUsageContract {
                    id: format!(
                        "{}:{}:{}",
                        item.rule.get("id").and_then(Value::as_str).unwrap_or(""),
                        item.path,
                        js_number(item.line)
                    ),
                    matchers: usage_matchers(&item.rule)?,
                })
            })
            .collect::<CoreResult<Vec<_>>>()?;
        for analysis in boundary.analyze(&context.root, &contracts, None)? {
            analyses.insert(analysis.contract_id.clone(), analysis);
        }
    }
    for item in matched_modules {
        let key = format!(
            "{}:{}:{}",
            item.rule.get("id").and_then(Value::as_str).unwrap_or(""),
            item.path,
            js_number(item.line)
        );
        let mut finding = rule_finding(&item.rule, &item.path, item.line, &item.summary)?;
        if let Some(analysis) = analyses.get(&key) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
        findings.push(finding);
    }
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/go.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn go_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(go_detector_analyze(context)?.findings)
}

pub fn go_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn go_detector_new(load_rules: Option<&Value>) -> CoreResult<Value> {
    let _ = load_rules;
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "go",
        "inputs": {"fileNames": ["go.mod", "go.work"], "sourceExtensions": [".go"]},
    }))
}
