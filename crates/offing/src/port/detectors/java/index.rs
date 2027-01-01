//! Port of `src/detectors/java/index.ts`.

use super::jdk_version::jdk_rule_version;
use super::parse_catalog::{CatalogIndex, parse_catalog, parse_catalog_index};
use super::parse_gradle::parse_gradle;
use super::parse_pins::{
    jdk_declaration, mise_declarations_with_js, parse_java_version, parse_sdkmanrc,
    parse_tool_versions,
};
use super::parse_pom::{MAXIMUM_INPUT_BYTES, parse_pom};
use super::parse_wrapper::parse_wrapper;
use crate::port::detectors::package_support::{
    DeferredSourceUsage, SourceUsageBoundary, locale_cmp, resolve_path,
};
use crate::port::ebb_data::load_data_file;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::port::version_files::mise::MISE_FILE_NAMES;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference, Severity,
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
const JDK_PURL: &str = "pkg:generic/java";
const GRADLE_PURL: &str = "pkg:generic/gradle";

fn is_skipped_directory(name: &str) -> bool {
    SKIPPED_DIRECTORIES.contains(&name) || name == SKIPPED_LAST
}

fn is_gradle_file(name: &str) -> bool {
    matches!(name, "build.gradle" | "build.gradle.kts")
}

fn is_parser_file(name: &str) -> bool {
    matches!(
        name,
        "pom.xml"
            | "libs.versions.toml"
            | "gradle-wrapper.properties"
            | ".java-version"
            | ".sdkmanrc"
            | ".tool-versions"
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
    for (name, is_directory, is_file, is_symlink) in entries {
        if is_symlink {
            continue;
        }
        if is_directory {
            if !is_skipped_directory(&name) {
                walk(files, &resolve_path(directory, &[&name]), depth + 1);
            }
        } else if is_file
            && (is_parser_file(&name)
                || is_gradle_file(&name)
                || MISE_FILE_NAMES.contains(name.as_str()))
        {
            files.push(resolve_path(directory, &[&name]));
        }
    }
}

pub fn candidate_files(root: &str) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    walk(&mut files, root, 0);
    Ok(files)
}

fn read_java_file(file: &str) -> Option<String> {
    let metadata = std::fs::metadata(file).ok()?;
    if metadata.len() > MAXIMUM_INPUT_BYTES as u64 {
        return None;
    }
    let bytes = std::fs::read(file).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn rules_by_purl(rules: &[Value]) -> IndexMap<String, Vec<Value>> {
    let mut map: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        map.entry(purl.to_owned()).or_default().push(rule.clone());
    }
    map
}

fn matches(rule: &Value, version: &str) -> bool {
    matches!(rule_covers(rule, version), Ok(true))
}

fn is_source_usage_rule(rule: &Value) -> bool {
    let scope = rule
        .get("usageScope")
        .and_then(Value::as_str)
        .or_else(|| rule.pointer("/x-usage/scope").and_then(Value::as_str));
    scope == Some("source")
}

fn role_text(role: &str) -> &'static str {
    match role {
        "toolchain" => "the JDK that builds the project",
        "pin" => "the pinned JDK",
        "compile-level" => "the language level the code is compiled for",
        _ => "",
    }
}

fn maven_purl(group: &str, artifact: &str) -> CoreResult<String> {
    let purl = velella_ebb::purl::PackageUrl {
        kind: "maven".to_owned(),
        namespace: Some(group.to_owned()),
        name: artifact.to_owned(),
        ..Default::default()
    };
    velella_ebb::purl::format_purl(&purl).map_err(|error| {
        let name = match error.code.as_str() {
            "invalid-purl" => "PurlError",
            _ => "EbbError",
        };
        JsError::new(name, error.message).with_code(error.code.as_str())
    })
}

fn merge_catalogs(indexes: &[CatalogIndex]) -> Option<CatalogIndex> {
    if indexes.is_empty() {
        return None;
    }
    let mut merged = CatalogIndex::default();
    for index in indexes {
        for (key, value) in &index.versions {
            merged.versions.insert(key.clone(), value.clone());
        }
        for (key, value) in &index.libraries {
            merged.libraries.insert(key.clone(), value.clone());
        }
        for (key, value) in &index.plugins {
            merged.plugins.insert(key.clone(), value.clone());
        }
    }
    Some(merged)
}

struct Located {
    path: String,
    declaration: Value,
}

fn parse_named(name: &str, contents: &str) -> CoreResult<Vec<Value>> {
    match name {
        "pom.xml" => parse_pom(contents),
        "libs.versions.toml" => parse_catalog(contents),
        "gradle-wrapper.properties" => Ok(parse_wrapper(contents)),
        ".java-version" => parse_java_version(contents),
        ".sdkmanrc" => parse_sdkmanrc(contents),
        ".tool-versions" => parse_tool_versions(contents),
        _ => Err(JsError::error("missing parser")),
    }
}

fn collect_declarations(
    root: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<Located>> {
    let files = candidate_files(root)?;
    struct Loaded {
        path: String,
        name: String,
        contents: String,
    }
    let mut loaded = Vec::new();
    let mut catalogs = Vec::new();
    for file in files {
        let Some(contents) = read_java_file(&file) else {
            continue;
        };
        let name = std::path::Path::new(&file)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name == "libs.versions.toml" {
            catalogs.push(parse_catalog_index(&contents));
        }
        loaded.push(Loaded {
            path: relative_posix(root, &file)?,
            name,
            contents,
        });
    }
    let merged_catalog = merge_catalogs(&catalogs);
    let mut located = Vec::new();
    for loaded in loaded {
        let declarations = if is_gradle_file(&loaded.name) {
            parse_gradle(&loaded.contents, merged_catalog.as_ref())
        } else if MISE_FILE_NAMES.contains(loaded.name.as_str()) {
            mise_declarations_with_js(
                &loaded.path,
                &loaded.contents,
                |purl, value, line| {
                    if purl != JDK_PURL {
                        return None;
                    }
                    let declaration = jdk_declaration(&json!("pin"), value, line).unwrap_or(None);
                    Some(declaration.into_iter().collect())
                },
                unclassified,
            )?
        } else {
            parse_named(&loaded.name, &loaded.contents)?
        };
        for declaration in declarations {
            located.push(Located {
                path: loaded.path.clone(),
                declaration,
            });
        }
    }
    Ok(located)
}

enum SeverityMode {
    Rule,
    Medium,
}

enum Judgment {
    Dynamic {
        role: String,
        value: String,
        line: f64,
    },
    NoData {
        component: String,
        reference: String,
        reason: String,
        line: f64,
    },
    Match {
        candidates: Option<Vec<Value>>,
        version: String,
        subject: String,
        severity: SeverityMode,
    },
}

fn judge_declaration(
    rules: &IndexMap<String, Vec<Value>>,
    declaration: &Value,
) -> CoreResult<Option<Judgment>> {
    let kind = declaration
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("");
    if kind == "dynamic" {
        return Ok(Some(Judgment::Dynamic {
            role: declaration
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            value: declaration
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            line: declaration
                .get("line")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
        }));
    }
    if kind == "jdk" {
        let role = declaration
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("");
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let major = declaration
            .get("major")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        return Ok(Some(Judgment::Match {
            candidates: rules.get(JDK_PURL).cloned(),
            version: jdk_rule_version(major)?,
            subject: format!("JDK {value}, {},", role_text(role)),
            severity: if role == "compile-level" {
                SeverityMode::Medium
            } else {
                SeverityMode::Rule
            },
        }));
    }
    if kind == "dependency" {
        let group = declaration
            .get("group")
            .and_then(Value::as_str)
            .unwrap_or("");
        let artifact = declaration
            .get("artifact")
            .and_then(Value::as_str)
            .unwrap_or("");
        let version = declaration
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("");
        let purl = maven_purl(group, artifact)?;
        return Ok(Some(Judgment::Match {
            candidates: rules.get(&purl).cloned(),
            version: version.to_owned(),
            subject: format!("{group}:{artifact}:{version}"),
            severity: SeverityMode::Rule,
        }));
    }
    if kind == "gradle-wrapper" {
        let value = declaration
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("");
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let candidates = rules.get(GRADLE_PURL);
        if candidates.is_none_or(Vec::is_empty) {
            return Ok(Some(Judgment::NoData {
                component: GRADLE_PURL.to_owned(),
                reference: value.to_owned(),
                reason: "no-data: Ebb has no lifecycle rule for Gradle".to_owned(),
                line,
            }));
        }
        return Ok(Some(Judgment::Match {
            candidates: candidates.cloned(),
            version: value.to_owned(),
            subject: format!("Gradle {value}"),
            severity: SeverityMode::Rule,
        }));
    }
    Ok(None)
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

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &[Value],
    boundary: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let mut unclassified = Vec::new();
    let located = collect_declarations(&context.root, &mut unclassified)?;
    if located.is_empty() && unclassified.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let filtered: Vec<Value> = rules
        .iter()
        .filter(|rule| !is_source_usage_rule(rule))
        .cloned()
        .collect();
    let rules = rules_by_purl(&filtered);
    let mut findings = Vec::new();
    let mut with_usage: Vec<(String, Value)> = Vec::new();

    for Located { path, declaration } in located {
        let line = declaration
            .get("line")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let Some(judgment) = judge_declaration(&rules, &declaration)? else {
            continue;
        };
        match judgment {
            Judgment::Dynamic { role, value, line } => {
                unclassified.push(DetectorUnclassifiedReference {
                    component: "java".to_owned(),
                    reference: value,
                    reason: format!(
                        "the JDK version of {} is a property, expression, or floating value, which Offing does not expand",
                        role_text(&role)
                    ),
                    location: SourceLocation {
                        path,
                        line: Some(line),
                        column: None,
                        json_pointer: None,
                    },
                });
            }
            Judgment::NoData {
                component,
                reference,
                reason,
                line,
            } => {
                unclassified.push(DetectorUnclassifiedReference {
                    component,
                    reference,
                    reason,
                    location: SourceLocation {
                        path,
                        line: Some(line),
                        column: None,
                        json_pointer: None,
                    },
                });
            }
            Judgment::Match {
                candidates,
                version,
                subject,
                severity,
            } => {
                let rule = candidates
                    .as_ref()
                    .and_then(|candidates| candidates.iter().find(|rule| matches(rule, &version)))
                    .cloned();
                let Some(rule) = rule else {
                    continue;
                };
                let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
                let id = format!("{rule_id}:{path}:{}", js_number(line));
                if rule
                    .get("usage")
                    .and_then(Value::as_array)
                    .is_some_and(|usage| !usage.is_empty())
                {
                    with_usage.push((id, rule.clone()));
                }
                let summary_rule = rule
                    .get("summary")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let summary = format!("{path} declares {subject}. {summary_rule}");
                let mut finding = rule_finding(&rule, &path, line, &summary)?;
                if matches!(severity, SeverityMode::Medium) {
                    finding.severity = Severity::Medium;
                }
                findings.push(finding);
            }
        }
    }
    attach_usage(&context.root, &mut findings, &with_usage, boundary)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

fn rules_from_data() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/java.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn java_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(java_detector_analyze(context)?.findings)
}

pub fn java_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    if candidate_files(&context.root)?.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified: Vec::new(),
        });
    }
    let rules = rules_from_data()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage)
}

pub fn java_detector_inputs() -> Value {
    json!({
        "fileNames": [
            "pom.xml",
            "build.gradle",
            "build.gradle.kts",
            "libs.versions.toml",
            "gradle-wrapper.properties",
            ".java-version",
            ".sdkmanrc",
            ".tool-versions",
            "mise.toml",
            ".mise.toml",
        ],
        "sourceExtensions": [".java", ".kt"],
    })
}

pub fn java_detector_new(_load_rules: Option<&Value>) -> CoreResult<Value> {
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "id": "java",
        "inputs": java_detector_inputs(),
    }))
}
