//! Port of `src/detectors/shell/index.ts`.

use regex::Regex;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

use crate::port::detectors::kubernetes::index::repo_fs;
use crate::port::detectors::shell::parse_powershell::parse_power_shell;
use crate::port::detectors::shell::parse_workflow::parse_workflow;
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, js_trim};
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::verdict::rule_covers;
use crate::types::{DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs};
use velella_ebb::purl::purl_identity;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 2000;
const SKIPPED_DIRECTORIES: &[&str] = &[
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
const SCRIPT_EXTENSIONS: &[&str] = &[".ps1", ".psm1", ".psd1"];
const WORKFLOW_EXTENSIONS: &[&str] = &[".yml", ".yaml"];
const OPEN_END: &str = "999999999";

static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\d+)\.(\d+)(?:\.(\d+))?(?:\.\d+)?(?:-[0-9A-Za-z][0-9A-Za-z._-]*)?$")
        .expect("powershell shell version regex")
});

fn lower_ends_with_any(name: &str, extensions: &[&str]) -> bool {
    let lower = name.to_lowercase();
    extensions
        .iter()
        .any(|extension| lower.ends_with(extension))
}

/// Candidate shell script and workflow files in walk order.
pub fn shell_files(root: &str) -> Vec<String> {
    let mut files = Vec::new();
    fn walk(directory: &str, depth: usize, in_workflows: bool, files: &mut Vec<String>) {
        if depth > MAXIMUM_DEPTH || files.len() >= MAXIMUM_FILES {
            return;
        }
        let entries = repo_fs::read_entries(directory);
        for entry in entries {
            if entry.is_symbolic_link {
                continue;
            }
            let name = entry.name.to_lowercase();
            if entry.is_directory {
                if SKIPPED_DIRECTORIES.contains(&entry.name.as_str()) {
                    continue;
                }
                let base_name = Path::new(directory)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                walk(
                    &entry.path,
                    depth + 1,
                    entry.name == "workflows" && base_name == ".github",
                    files,
                );
            } else if entry.is_file
                && (lower_ends_with_any(&name, SCRIPT_EXTENSIONS)
                    || (in_workflows && lower_ends_with_any(&name, WORKFLOW_EXTENSIONS)))
            {
                files.push(entry.path);
            }
        }
    }
    walk(root, 0, false, &mut files);
    files
}

/// Whether a file is a PowerShell script or a workflow file.
pub fn classify(path: &str) -> &'static str {
    if lower_ends_with_any(path, SCRIPT_EXTENSIONS) {
        "script"
    } else {
        "workflow"
    }
}

fn powershell_rules(rules: &[Value]) -> Vec<Value> {
    let target = purl_identity("pkg:generic/powershell").ok();
    rules
        .iter()
        .filter(|rule| {
            rule.get("purl")
                .and_then(Value::as_str)
                .and_then(|purl| purl_identity(purl).ok())
                == target
        })
        .cloned()
        .collect()
}

fn contains_all(rule: &Value, versions: &[String]) -> bool {
    versions
        .iter()
        .all(|version| rule_covers(rule, version).unwrap_or(false))
}

/// The first rule whose VERS range contains every release the declared version could mean.
pub fn rule_for_declared(rules: &[Value], value: &str) -> Option<Value> {
    let captures = VERSION.captures(js_trim(value))?;
    let major = captures.get(1).map(|group| group.as_str()).unwrap_or("");
    let minor = captures.get(2).map(|group| group.as_str()).unwrap_or("");
    let patch = captures.get(3).map(|group| group.as_str());
    let low = format!("{major}.{minor}.{}", patch.unwrap_or("0"));
    let high = format!("{major}.{minor}.{}", patch.unwrap_or(OPEN_END));
    let versions = if low == high {
        vec![low]
    } else {
        vec![low, high]
    };
    rules
        .iter()
        .find(|rule| contains_all(rule, &versions))
        .cloned()
}

/// Analyze a repository with an injected rule set.
pub fn shell_detector_analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    let files = shell_files(&context.root);
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let rules = powershell_rules(rules);
    let mut findings = Vec::new();
    for file in files {
        let Some(contents) = repo_fs::read_text(&file) else {
            continue;
        };
        let path = crate::port::paths::relative_posix(&context.root, &file)?;
        if classify(&file) == "script" {
            for declaration in parse_power_shell(&contents) {
                if let Some(rule) = rule_for_declared(&rules, &declaration.value) {
                    let summary = format!(
                        "{path} requires PowerShell {}. {}",
                        declaration.value,
                        rule.get("summary").and_then(Value::as_str).unwrap_or("")
                    );
                    findings.push(rule_finding(
                        &rule,
                        &path,
                        declaration.line as f64,
                        &summary,
                    )?);
                }
            }
        } else {
            for declaration in parse_workflow(&contents) {
                if declaration.kind != "image"
                    || declaration.product.as_deref() != Some("powershell")
                {
                    continue;
                }
                if let Some(rule) = rule_for_declared(&rules, &declaration.value) {
                    let summary = format!(
                        "{path} runs mcr.microsoft.com/powershell:{}. {}",
                        declaration.value,
                        rule.get("summary").and_then(Value::as_str).unwrap_or("")
                    );
                    findings.push(rule_finding(
                        &rule,
                        &path,
                        declaration.line as f64,
                        &summary,
                    )?);
                }
            }
        }
    }
    sort_findings(&mut findings)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified: Vec::new(),
    })
}

/// Analyze a repository with the active bundled registry.
pub fn shell_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let registry = load_data_file("registry/shell.json")?;
    let rules = registry
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    shell_detector_analyze_with_rules(context, &rules)
}

pub fn shell_detector_scan_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    Ok(shell_detector_analyze_with_rules(context, rules)?.findings)
}

pub fn shell_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(shell_detector_analyze(context)?.findings)
}

#[derive(Clone, Copy, Debug)]
pub struct ShellDetector;

impl ShellDetector {
    pub const ID: &'static str = "shell";

    pub fn inputs() -> DetectorInputs {
        DetectorInputs {
            file_names: None,
            extensions: Some(
                SCRIPT_EXTENSIONS
                    .iter()
                    .map(|extension| (*extension).to_owned())
                    .collect(),
            ),
            directories: Some(vec![".github/workflows".into()]),
            source_extensions: None,
        }
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        shell_detector_scan(context)
    }

    pub fn analyze(&self, context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
        shell_detector_analyze(context)
    }
}

pub fn shell_detector() -> ShellDetector {
    ShellDetector
}
