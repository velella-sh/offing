//! Port of `src/detectors/scala/index.ts`.

use super::parse_build_properties::parse_build_properties;
use super::parse_build_sbt::parse_build_sbt;
use super::parse_scala_version::parse_scala_version;
use crate::port::detectors::package_support::{locale_cmp, resolve_path};
// locale_cmp orders directory entries while walking the repository.
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::CoreResult;
use crate::port::rule_finding::{rule_finding, sort_findings};
use crate::port::verdict::rule_covers;
use crate::types::{DetectorAnalysis, DetectorContext, DetectorFinding};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_DEPTH: usize = 8;
const MAXIMUM_FILES: usize = 500;
const SCALA_PURL: &str = "pkg:generic/scala";
const SBT_PURL: &str = "pkg:generic/sbt";

static EXACT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$").expect("exact version")
});

fn is_skipped_directory(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "node_modules"
            | "vendor"
            | "dist"
            | "build"
            | "target"
            | ".venv"
            | "venv"
            | ".bloop"
            | ".metals"
            | ".scala-build"
            | "fixtures"
            | "__fixtures__"
            | "testdata"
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
            file_type.is_symlink(),
        ));
    }
    entries.sort_by(|left, right| locale_cmp(&left.0, &right.0));
    let directory_is_project = std::path::Path::new(directory)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("project");
    for (name, is_directory, is_file, is_symlink) in entries {
        if is_symlink {
            continue;
        }
        if is_directory {
            if !is_skipped_directory(&name) {
                walk(files, &resolve_path(directory, &[&name]), depth + 1);
            }
        } else if is_file
            && (name == ".scala-version"
                || name == "build.sbt"
                || (name == "build.properties" && directory_is_project))
        {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn scala_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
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

pub fn covers_every_version(rule: &Value) -> bool {
    rule.get("vers")
        .and_then(Value::as_str)
        .and_then(|vers| velella_ebb::vers::parse_vers_lenient(vers).ok())
        .is_some_and(|range| range.all)
}

pub fn rule_for_declared(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    if EXACT_VERSION.is_match(value) {
        first_matching_rule(rules, value)
    } else {
        Ok(rules
            .iter()
            .find(|rule| covers_every_version(rule))
            .cloned())
    }
}

fn field_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn field_line(value: &Value) -> f64 {
    value.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
) -> CoreResult<DetectorAnalysis> {
    let files = scala_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let scala_rules: Vec<Value> = rules
        .iter()
        .filter(|rule| field_str(rule, "purl") == SCALA_PURL)
        .cloned()
        .collect();
    let sbt_rules: Vec<Value> = rules
        .iter()
        .filter(|rule| field_str(rule, "purl") == SBT_PURL)
        .cloned()
        .collect();
    let mut findings: Vec<DetectorFinding> = Vec::new();

    for file in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let contents = String::from_utf8_lossy(&bytes).into_owned();
        let path = relative_posix(&context.root, &file)?;
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name == ".scala-version" {
            for declaration in parse_scala_version(&contents) {
                let value = field_str(&declaration, "value");
                let line = field_line(&declaration);
                if let Some(rule) = first_matching_rule(&scala_rules, value)? {
                    let rule_summary = field_str(&rule, "summary");
                    let summary = format!("{path} pins Scala {value}. {rule_summary}");
                    findings.push(rule_finding(&rule, &path, line, &summary)?);
                }
            }
        } else if name == "build.sbt" {
            for declaration in parse_build_sbt(&contents) {
                let value = field_str(&declaration, "value");
                let line = field_line(&declaration);
                if let Some(rule) = rule_for_declared(&scala_rules, value)? {
                    let rule_summary = field_str(&rule, "summary");
                    let summary = format!("{path} declares Scala {value}. {rule_summary}");
                    findings.push(rule_finding(&rule, &path, line, &summary)?);
                }
            }
        } else if name == "build.properties" {
            for declaration in parse_build_properties(&contents) {
                let value = field_str(&declaration, "value");
                let line = field_line(&declaration);
                if let Some(rule) = first_matching_rule(&sbt_rules, value)? {
                    let rule_summary = field_str(&rule, "summary");
                    let summary = format!("{path} pins sbt {value}. {rule_summary}");
                    findings.push(rule_finding(&rule, &path, line, &summary)?);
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

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/scala.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn scala_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(scala_detector_analyze(context)?.findings)
}

pub fn scala_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    if scala_files(&context.root)?.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules)
}

pub fn scala_detector_inputs() -> Value {
    json!({
        "fileNames": [".scala-version", "build.sbt", "build.properties"],
    })
}

pub fn scala_detector_new(_load_rules: Option<&Value>) -> CoreResult<Value> {
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "scala",
        "inputs": scala_detector_inputs(),
    }))
}
