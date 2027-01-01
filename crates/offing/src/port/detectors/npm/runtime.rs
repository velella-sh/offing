//! Port of `src/detectors/npm/runtime.ts`.

use crate::port::detectors::npm::dev_engines::{dev_engine_entries, other_dev_engine_findings};
use crate::port::detectors::npm::manifest::declaration_line;
use crate::port::detectors::npm::project::NpmProject;
use crate::port::detectors::npm::runtime_rules::{RuntimeRuleContext, matching_runtime_rules};
use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::package_support::{
    js_number, mise_declarations_with, no_version_data_reference, optional_truthy, resolve_path,
};
use crate::port::detectors::read_optional::read_optional;
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, js_trim};
use crate::port::version_files::mise::MISE_FILES;
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use crate::types::{
    Confidence, DetectorFinding, DetectorUnclassifiedReference, EvidenceSource, MigrationGuidance,
    Severity, SourceLocation,
};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

pub use crate::port::detectors::npm::runtime_rules::runtime_rule_context;

const NODE_PURL: &str = "pkg:generic/nodejs";
static LONG_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?[0-9]+(?:\.[0-9]+){0,2}$").expect("node version"));

#[derive(Clone, Debug)]
pub struct RuntimeDeclaration {
    pub path: String,
    pub line: f64,
    pub value: String,
    pub kind: &'static str,
}

fn manifest_runtime_declarations(
    path: &str,
    contents: &str,
    manifest: &Value,
) -> CoreResult<Vec<RuntimeDeclaration>> {
    let mut declarations = Vec::new();
    if let Some(node) = manifest
        .pointer("/engines/node")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        declarations.push(RuntimeDeclaration {
            path: path.to_owned(),
            line: declaration_line(contents, "engines", "node")?,
            value: node.to_owned(),
            kind: "compatibility range",
        });
    }
    if let Some(node) = manifest
        .pointer("/volta/node")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        declarations.push(RuntimeDeclaration {
            path: path.to_owned(),
            line: declaration_line(contents, "volta", "node")?,
            value: node.to_owned(),
            kind: "pinned runtime",
        });
    }
    Ok(declarations)
}

fn rule_string<'a>(rule: &'a Value, key: &str) -> &'a str {
    rule.get(key).and_then(Value::as_str).unwrap_or("")
}

fn declaration_finding(
    root: &str,
    declaration: &RuntimeDeclaration,
    rule: &Value,
    detected_major: f64,
) -> CoreResult<DetectorFinding> {
    let scheduled = rule
        .get("scheduled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let severity_text = if declaration.kind == "pinned runtime" || scheduled {
        rule_string(rule, "severity")
    } else {
        "medium"
    };
    let path = relative_posix(root, &declaration.path)?;
    let severity: Severity = serde_json::from_value(Value::String(severity_text.to_owned()))
        .map_err(|error| crate::port::required::JsError::error(error.to_string()))?;
    let sources: Vec<EvidenceSource> = serde_json::from_value(
        rule.get("sources")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())),
    )
    .map_err(|error| crate::port::required::JsError::error(error.to_string()))?;
    Ok(DetectorFinding {
        id: format!(
            "{}:{path}:{}",
            rule_string(rule, "id"),
            js_number(declaration.line)
        ),
        rule_id: rule_string(rule, "id").to_owned(),
        title: rule_string(rule, "title").to_owned(),
        summary: format!(
            "{} {} includes Node.js {}. {}",
            declaration.kind,
            declaration.value,
            js_number(detected_major),
            rule_string(rule, "summary")
        ),
        severity,
        confidence: Some(if declaration.kind == "compatibility range" {
            Confidence::Range
        } else {
            Confidence::Exact
        }),
        location: SourceLocation {
            path,
            line: Some(declaration.line),
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: optional_truthy(rule, "replacement")?,
        requires: None,
        deadline: optional_truthy(rule, "deadline")?,
        support: None,
        sources,
        advisory_ids: None,
        usages: None,
        impact: None,
        migration: optional_truthy::<MigrationGuidance>(rule, "migration")?,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

pub fn tool_runtime_declarations(
    root: &str,
    directory: &str,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<RuntimeDeclaration>> {
    let mut declarations = Vec::new();
    for filename in [".nvmrc", ".node-version"] {
        let path = resolve_path(root, &[directory, filename]);
        if let Some(contents) = read_optional(&path)? {
            let value = js_trim(&contents);
            if !value.is_empty() {
                declarations.push(RuntimeDeclaration {
                    path,
                    line: 1.0,
                    value: value.to_owned(),
                    kind: "pinned runtime",
                });
            }
        }
    }
    let asdf = resolve_path(root, &[directory, ".tool-versions"]);
    let asdf_contents = read_optional(&asdf)?.unwrap_or_default();
    for entry in parse_tool_version_entries(&asdf_contents, None)? {
        if entry.get("tool").and_then(Value::as_str) != Some("nodejs") {
            continue;
        }
        let line = entry.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        for value in entry
            .get("versions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if LONG_VERSION.is_match(value) {
                declarations.push(RuntimeDeclaration {
                    path: asdf.clone(),
                    line,
                    value: value.to_owned(),
                    kind: "pinned runtime",
                });
            }
        }
    }
    for filename in MISE_FILES {
        let path = resolve_path(root, &[directory, filename]);
        let Some(contents) = read_optional(&path)? else {
            continue;
        };
        let relative = relative_posix(root, &path)?;
        let pins = mise_declarations_with(
            &relative,
            &contents,
            |purl, value, line| {
                if purl != NODE_PURL {
                    return None;
                }
                Some(
                    if LONG_VERSION.is_match(value) || semver_shim::valid(value).is_some() {
                        vec![json!({"value": value, "line": line})]
                    } else {
                        Vec::new()
                    },
                )
            },
            unclassified,
        )?;
        for pin in pins {
            declarations.push(RuntimeDeclaration {
                path: path.clone(),
                line: pin.get("line").and_then(Value::as_f64).unwrap_or(0.0),
                value: pin
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                kind: "pinned runtime",
            });
        }
    }
    Ok(declarations)
}

fn runtime_declarations(
    root: &str,
    project: Option<&NpmProject>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<RuntimeDeclaration>> {
    let mut declarations = if let Some(project) = project {
        manifest_runtime_declarations(&project.manifest_path, &project.contents, &project.manifest)?
    } else {
        Vec::new()
    };
    if let Some(project) = project {
        for entry in dev_engine_entries(&project.contents, "runtime")? {
            if entry.name != "node" && entry.name != "nodejs" {
                continue;
            }
            if js_trim(&entry.version).is_empty()
                || semver_shim::valid_range(&entry.version).is_none()
            {
                let relative = relative_posix(root, &project.manifest_path)?;
                let reference = if entry.version.is_empty() {
                    entry.name.clone()
                } else {
                    entry.version.clone()
                };
                unclassified.push(no_version_data_reference(
                    &relative, entry.line, NODE_PURL, &reference,
                ));
            } else {
                declarations.push(RuntimeDeclaration {
                    path: project.manifest_path.clone(),
                    line: entry.line,
                    value: entry.version,
                    kind: "compatibility range",
                });
            }
        }
    }
    declarations.extend(tool_runtime_declarations(
        root,
        project
            .map(|project| project.directory.as_str())
            .unwrap_or(""),
        unclassified,
    )?);
    Ok(declarations)
}

pub fn judge_runtime_declarations(
    root: &str,
    declarations: &[RuntimeDeclaration],
    node_rules: &[Value],
    context: &RuntimeRuleContext,
    seen: &mut HashSet<String>,
) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    for declaration in declarations {
        let include_scheduled = std::path::Path::new(&declaration.path)
            .file_name()
            .and_then(|name| name.to_str())
            != Some(".tool-versions");
        let matches =
            matching_runtime_rules(&declaration.value, node_rules, context, include_scheduled)?;
        for (rule, major) in matches {
            let key = format!(
                "{}:{}:{}",
                rule_string(&rule, "id"),
                declaration.path,
                js_number(declaration.line)
            );
            if seen.contains(&key) {
                continue;
            }
            findings.push(declaration_finding(root, declaration, &rule, major)?);
            seen.insert(key);
        }
    }
    Ok(findings)
}

pub fn runtime_findings(
    root: &str,
    project: Option<&NpmProject>,
    node_rules: &[Value],
    context: &RuntimeRuleContext,
    seen: &mut HashSet<String>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
    deno_rules: &[Value],
) -> CoreResult<Vec<DetectorFinding>> {
    let declarations = runtime_declarations(root, project, unclassified)?;
    let mut findings = Vec::new();
    if let Some(project) = project {
        let path = relative_posix(root, &project.manifest_path)?;
        findings.extend(other_dev_engine_findings(
            &path,
            &project.contents,
            unclassified,
            deno_rules,
        )?);
    }
    findings.extend(judge_runtime_declarations(
        root,
        &declarations,
        node_rules,
        context,
        seen,
    )?);
    Ok(findings)
}
