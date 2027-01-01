//! Port of `src/detectors/ruby/index.ts`.

use super::parse_gemfile::parse_gemfile;
use super::parse_gemfile_lock::parse_gemfile_lock;
use super::parse_ruby_requirement::allowed_ruby_lines;
use super::parse_ruby_runtime::{
    PINNED_RUBY_VERSION, js_trim, parse_ruby_version, parse_tool_versions,
};
use crate::port::detectors::java::parse_pins::mise_declarations_with_js;
use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, locale_cmp, resolve_path,
};
use crate::port::ebb_data::load_data_file;
use crate::port::lifecycle_event::is_component_impact_rule;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::rule_finding;
use crate::port::runtime_identity::detector_identity;
use crate::port::verdict::rule_covers;
use crate::port::version_files::mise::MISE_FILE_NAMES;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceLocation, SourceUsageContract, UsageMatcher,
};
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::HashMap;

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
const RUNTIME_PURL: &str = "pkg:generic/ruby";
const GEM_PURL_PREFIX: &str = "pkg:gem/";

pub trait RubyUsageBoundary: SourceUsageBoundary {
    fn find_ruby_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>>;
}

impl RubyUsageBoundary for DeferredSourceUsage {
    fn find_ruby_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        crate::port::usage::dynamic_references::find_ruby_dynamic_references(root, None)
            .map_err(|error| JsError::error(error.to_string()))?
            .into_iter()
            .map(|reference| {
                serde_json::to_value(reference).map_err(|error| JsError::error(error.to_string()))
            })
            .collect()
    }
}

fn is_ruby_file(name: &str) -> bool {
    matches!(
        name,
        ".ruby-version" | ".tool-versions" | "Gemfile" | "Gemfile.lock"
    ) || MISE_FILE_NAMES.contains(name)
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
            if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                walk(files, &resolve_path(directory, &[&name]), depth + 1);
            }
        } else if is_file && is_ruby_file(&name) {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn ruby_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

pub fn runtime_version(value: &str) -> String {
    let without_prefix = value.strip_prefix("ruby-").unwrap_or(value);
    let bytes = without_prefix.as_bytes();
    let mut index = bytes.len();
    while index > 0 {
        let position = index - 1;
        if bytes[position] == b'p'
            && position + 1 < bytes.len()
            && bytes[position + 1..].iter().all(u8::is_ascii_digit)
        {
            return without_prefix[..position].to_owned();
        }
        index = position;
    }
    without_prefix.to_owned()
}

pub fn display_runtime_version(value: &str) -> String {
    value.strip_prefix("ruby-").unwrap_or(value).to_owned()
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

fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    let name = match error.code.as_str() {
        "invalid-version" => "VersError",
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(error.code.as_str())
}

pub fn covers_every_version(rule: &Value) -> CoreResult<bool> {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or("");
    let parsed = velella_ebb::vers::parse_vers_lenient(vers).map_err(ebb_error)?;
    Ok(parsed.all)
}

struct ScanState {
    findings: Vec<DetectorFinding>,
    with_usage: Vec<(String, Value)>,
}

impl ScanState {
    fn report_finding(
        &mut self,
        rule: &Value,
        path: &str,
        line: f64,
        summary: &str,
    ) -> CoreResult<()> {
        let finding = rule_finding(rule, path, line, summary)?;
        let id = finding.id.clone();
        self.findings.push(finding);
        if rule
            .get("usage")
            .and_then(Value::as_array)
            .is_some_and(|usage| !usage.is_empty())
        {
            self.with_usage.push((id, rule.clone()));
        }
        Ok(())
    }
}

struct RuleIndex {
    runtime_rules: Vec<Value>,
    gem_rules: IndexMap<String, Vec<Value>>,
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

fn index_rules(rules: &[Value]) -> CoreResult<RuleIndex> {
    let mut gem_rules: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        let Some(rest) = purl.strip_prefix(GEM_PURL_PREFIX) else {
            continue;
        };
        let name =
            decode_uri_component(rest).ok_or_else(|| JsError::new("URIError", "URI malformed"))?;
        gem_rules.entry(name).or_default().push(rule.clone());
    }
    let mut runtime_rules = Vec::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        if detector_identity(purl)? == RUNTIME_PURL {
            runtime_rules.push(rule.clone());
        }
    }
    Ok(RuleIndex {
        runtime_rules,
        gem_rules,
    })
}

fn end_of_life_ceiling(runtime_rules: &[Value], requirement: &str) -> CoreResult<Option<Value>> {
    let parts: Vec<String> = requirement
        .split(',')
        .map(|part| js_trim(part).to_owned())
        .collect();
    let Some(lines) = allowed_ruby_lines(&parts) else {
        return Ok(None);
    };
    let mut last = None;
    for line in lines {
        let Some(rule) = first_matching_rule(runtime_rules, &format!("{line}.0"))? else {
            return Ok(None);
        };
        last = Some(rule);
    }
    Ok(last)
}

fn declaration_parts(declaration: &Value) -> (&str, &str, f64) {
    let value = declaration
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("");
    let name = declaration
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("");
    let line = declaration
        .get("line")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    (name, value, line)
}

fn report_runtime(
    state: &mut ScanState,
    runtime_rules: &[Value],
    path: &str,
    declaration: &Value,
    verb: &str,
) -> CoreResult<()> {
    let (_name, value, line) = declaration_parts(declaration);
    let rule = match first_matching_rule(runtime_rules, &runtime_version(value))? {
        Some(rule) => Some(rule),
        None => end_of_life_ceiling(runtime_rules, value)?,
    };
    if let Some(rule) = rule {
        let rule_summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        let summary = format!(
            "{path} {verb} Ruby {}. {rule_summary}",
            display_runtime_version(value)
        );
        state.report_finding(&rule, path, line, &summary)?;
    }
    Ok(())
}

fn report_declared_gem(
    state: &mut ScanState,
    gem_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let (name, value, line) = declaration_parts(declaration);
    let Some(rules) = gem_rules.get(name) else {
        return Ok(());
    };
    for rule in rules {
        if covers_every_version(rule)? {
            let rule_summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
            let summary = format!("{path} declares {name} {value}. {rule_summary}");
            state.report_finding(rule, path, line, &summary)?;
        }
    }
    Ok(())
}

fn report_resolved_gem(
    state: &mut ScanState,
    gem_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    declaration: &Value,
) -> CoreResult<()> {
    let (name, value, line) = declaration_parts(declaration);
    let rules = gem_rules.get(name).map(Vec::as_slice).unwrap_or(&[]);
    if let Some(rule) = first_matching_rule(rules, value)? {
        let rule_summary = rule.get("summary").and_then(Value::as_str).unwrap_or("");
        let summary = format!("{path} resolves {name} {value}. {rule_summary}");
        state.report_finding(&rule, path, line, &summary)?;
    }
    Ok(())
}

fn scan_gemfile(
    state: &mut ScanState,
    runtime_rules: &[Value],
    gem_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    for declaration in parse_gemfile(contents) {
        if declaration.get("kind").and_then(Value::as_str) == Some("ruby") {
            report_runtime(state, runtime_rules, path, &declaration, "requires")?;
        } else {
            report_declared_gem(state, gem_rules, path, &declaration)?;
        }
    }
    Ok(())
}

fn scan_gemfile_lock(
    state: &mut ScanState,
    runtime_rules: &[Value],
    gem_rules: &IndexMap<String, Vec<Value>>,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    for declaration in parse_gemfile_lock(contents) {
        if declaration.get("kind").and_then(Value::as_str) == Some("ruby") {
            report_runtime(state, runtime_rules, path, &declaration, "resolves")?;
        } else {
            report_resolved_gem(state, gem_rules, path, &declaration)?;
        }
    }
    Ok(())
}

fn scan_file(
    state: &mut ScanState,
    runtime_rules: &[Value],
    gem_rules: &IndexMap<String, Vec<Value>>,
    name: &str,
    path: &str,
    contents: &str,
) -> CoreResult<()> {
    if name == ".ruby-version" {
        for declaration in parse_ruby_version(contents) {
            report_runtime(state, runtime_rules, path, &declaration, "pins")?;
        }
    } else if name == ".tool-versions" {
        for declaration in parse_tool_versions(contents)? {
            report_runtime(state, runtime_rules, path, &declaration, "pins")?;
        }
    } else if name == "Gemfile" {
        scan_gemfile(state, runtime_rules, gem_rules, path, contents)?;
    } else if name == "Gemfile.lock" {
        scan_gemfile_lock(state, runtime_rules, gem_rules, path, contents)?;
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

fn attach_usages(
    root: &str,
    state: &mut ScanState,
    boundary: &dyn RubyUsageBoundary,
) -> CoreResult<Vec<DetectorUnclassifiedReference>> {
    if state.with_usage.is_empty() {
        return Ok(Vec::new());
    }
    let contracts = state
        .with_usage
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
    for finding in &mut state.findings {
        if let Some(analysis) = analyses.get(&finding.id) {
            finding.usages = Some(analysis.usages.clone());
            finding.impact = Some(analysis.impact.clone());
        }
    }
    let dynamic = boundary.find_ruby_dynamic_references(root)?;
    Ok(dynamic
        .into_iter()
        .map(|reference| {
            let path = reference.get("path").and_then(Value::as_str).unwrap_or("");
            let line = reference.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            let column = reference
                .get("column")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            DetectorUnclassifiedReference {
                component: "ruby".to_owned(),
                reference: reference
                    .get("reference")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                reason: reference
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: Some(column),
                    json_pointer: None,
                },
            }
        })
        .collect())
}

fn compare_findings(left: &DetectorFinding, right: &DetectorFinding) -> std::cmp::Ordering {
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
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn RubyUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let files = ruby_files(&context.root)?;
    if files.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let mut filtered = Vec::new();
    for rule in rules {
        if is_component_impact_rule(rule)? {
            filtered.push(rule.clone());
        }
    }
    let index = index_rules(&filtered)?;
    let mut state = ScanState {
        findings: Vec::new(),
        with_usage: Vec::new(),
    };
    let mut unclassified: Vec<DetectorUnclassifiedReference> = Vec::new();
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
        if MISE_FILE_NAMES.contains(name.as_str()) {
            let declarations = mise_declarations_with_js(
                &path,
                &contents,
                |purl, value, line| {
                    if purl != RUNTIME_PURL {
                        return None;
                    }
                    Some(if PINNED_RUBY_VERSION.is_match(value) {
                        vec![json!({"value": value, "line": line})]
                    } else {
                        Vec::new()
                    })
                },
                &mut unclassified,
            )?;
            for declaration in declarations {
                report_runtime(
                    &mut state,
                    &index.runtime_rules,
                    &path,
                    &declaration,
                    "pins",
                )?;
            }
            continue;
        }
        scan_file(
            &mut state,
            &index.runtime_rules,
            &index.gem_rules,
            &name,
            &path,
            &contents,
        )?;
    }
    unclassified.extend(attach_usages(&context.root, &mut state, boundary)?);
    state.findings.sort_by(compare_findings);
    Ok(DetectorAnalysis {
        findings: state.findings,
        unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/ruby.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn ruby_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(ruby_detector_analyze(context)?.findings)
}

pub fn ruby_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    if ruby_files(&context.root)?.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn ruby_detector_inputs() -> Value {
    json!({
        "fileNames": [
            ".ruby-version",
            ".tool-versions",
            "mise.toml",
            ".mise.toml",
            "Gemfile",
            "Gemfile.lock",
        ],
        "sourceExtensions": [".rb", ".rake", ".ru"],
    })
}

pub fn ruby_detector_new(_load_rules: Option<&Value>) -> CoreResult<Value> {
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "ruby",
        "inputs": ruby_detector_inputs(),
    }))
}
