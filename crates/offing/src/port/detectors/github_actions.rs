//! Port of `src/detectors/github-actions.ts`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::port::collation::locale_compare;
use crate::port::detectors::container::image_lifecycle::{ImageRules, load_image_rules};
use crate::port::detectors::github_actions_dotnet::{
    DotnetVersionClass, classify_dotnet_version, setup_dotnet_versions,
};
use crate::port::detectors::github_actions_images::judge_job_images;
use crate::port::detectors::github_actions_local::{follow_local_references, with_local_paths};
use crate::port::detectors::github_actions_matrix::matrix_note;
use crate::port::detectors::github_actions_node::{
    NodeVersionClass, classify_node_version, setup_node_versions,
};
use crate::port::detectors::github_actions_reference::{
    ResolvedReference, ResolvedSource, SHA_PATTERN, VERSION_PATTERN, resolve_reference,
};
use crate::port::detectors::github_actions_run_steps::judge_run_steps;
use crate::port::detectors::github_actions_runners::RunnerRuleIndex;
use crate::port::detectors::github_actions_runners::{judge_runners, runner_rule_index};
use crate::port::detectors::github_actions_runtime::judge_setup_python;
use crate::port::detectors::github_actions_setup::judge_setup_actions;
use crate::port::detectors::github_actions_workflow_commands::{
    WORKFLOW_COMMAND_PREFIX, workflow_command_findings,
};
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError, js_trim};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceLocation,
};

pub const DETECTOR_API_VERSION: &str = "1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionReference {
    pub action: String,
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub line: usize,
}

static USES_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*(?:-\s*)?uses\s*:\s*["']?([^\s#"']+)["']?(\s+#.*)?\s*$"#).unwrap()
});

pub fn action_rule_index(rules: &[Value]) -> IndexMap<String, Vec<Value>> {
    let mut index: IndexMap<String, Vec<Value>> = IndexMap::new();
    for rule in rules {
        let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        if id.starts_with(WORKFLOW_COMMAND_PREFIX) {
            continue;
        }
        let purl = rule.get("purl").and_then(Value::as_str).unwrap_or("");
        let Ok(parsed) = velella_ebb::purl::parse_purl(purl) else {
            continue;
        };
        if parsed.kind != "github" {
            continue;
        }
        let Some(namespace) = parsed.namespace.as_deref() else {
            continue;
        };
        let hint = rule
            .get("x-github-actions")
            .and_then(|value| value.get("action"))
            .and_then(Value::as_str);
        let action = match hint {
            Some(hint) => hint.to_lowercase(),
            None => {
                let parts: Vec<&str> = [
                    Some(namespace),
                    Some(parsed.name.as_str()),
                    parsed.subpath.as_deref(),
                ]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect();
                parts.join("/").to_lowercase()
            }
        };
        index.entry(action).or_default().push(rule.clone());
    }
    index
}

pub fn load_registry() -> CoreResult<(IndexMap<String, Vec<Value>>, RunnerRuleIndex)> {
    let data = load_data_file("registry/github-actions.json")?;
    let rules: Vec<Value> = data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok((action_rule_index(&rules), runner_rule_index(&rules)))
}

pub fn load_sha_registry_with(
    read: impl Fn(&str) -> CoreResult<Value>,
) -> CoreResult<HashMap<String, HashMap<String, String>>> {
    let value = read("registry/github-actions-shas.json")?;
    if value.get("schemaVersion").and_then(Value::as_str) != Some("ebb.github-actions-shas.v1") {
        return Err(JsError::error("Invalid GitHub Actions SHA registry"));
    }
    let Some(actions) = value.get("actions").and_then(Value::as_object) else {
        return Err(JsError::error("Invalid GitHub Actions SHA registry"));
    };
    let mut result = HashMap::new();
    for (action, references) in actions {
        if !action.contains('/') || !references.is_object() {
            return Err(JsError::error(format!(
                "Invalid GitHub Actions SHA registry entry for {action}"
            )));
        }
        let mut versions = HashMap::new();
        for (sha, version) in references.as_object().unwrap_or(&Map::new()).clone() {
            let Some(version) = version.as_str() else {
                return Err(JsError::error(format!(
                    "Invalid GitHub Actions SHA registry reference for {action}"
                )));
            };
            if !SHA_PATTERN.is_match(&sha) || !VERSION_PATTERN.is_match(version) {
                return Err(JsError::error(format!(
                    "Invalid GitHub Actions SHA registry reference for {action}"
                )));
            }
            versions.insert(sha.to_lowercase(), version.to_owned());
        }
        result.insert(action.to_lowercase(), versions);
    }
    Ok(result)
}

pub fn load_sha_registry() -> CoreResult<HashMap<String, HashMap<String, String>>> {
    load_sha_registry_with(load_data_file)
}

fn resolve_path(root: &str, parts: &[&str]) -> PathBuf {
    let mut path = PathBuf::from(root);
    for part in parts {
        path.push(part);
    }
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    }
}

/// The workflow files of one repository, sorted.
pub fn find_workflow_files(root: &str) -> CoreResult<Vec<String>> {
    static YAML: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.ya?ml$").unwrap());
    let directory = resolve_path(root, &[".github", "workflows"]);
    let entries = match std::fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => {
            let mut js = JsError::new(
                "Error",
                format!(
                    "ENOTDIR: not a directory, scandir '{}'",
                    directory.display()
                ),
            );
            js.code = Some("ENOTDIR".to_owned());
            return Err(js);
        }
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| JsError::error(error.to_string()))?;
        let file_type = entry
            .file_type()
            .map_err(|error| JsError::error(error.to_string()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_file() && YAML.is_match(&name) {
            files.push(directory.join(name).to_string_lossy().into_owned());
        }
    }
    files.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    Ok(files)
}

pub fn parse_action_references(contents: &str) -> Vec<ActionReference> {
    let mut references = Vec::new();
    for (index, raw) in contents.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let Some(captures) = USES_PATTERN.captures(line) else {
            continue;
        };
        let Some(target) = captures.get(1).map(|m| m.as_str()) else {
            continue;
        };
        if target.starts_with("./") || target.starts_with("docker://") {
            continue;
        }
        let Some(separator) = target.rfind('@') else {
            continue;
        };
        if separator == 0 || separator == target.len() - 1 {
            continue;
        }
        let comment = captures
            .get(2)
            .map(|m| js_trim(m.as_str()).to_owned())
            .filter(|value| !value.is_empty());
        references.push(ActionReference {
            action: target[..separator].to_lowercase(),
            reference: target[separator + 1..].to_owned(),
            comment,
            line: index + 1,
        });
    }
    references
}

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// A partial tag matches only a rule that covers the whole reported version line.
pub fn matching_action_rule(rules: &[Value], version: &str) -> Option<Value> {
    if !VERSION_PATTERN.is_match(version) {
        return None;
    }
    let trimmed = version.strip_prefix('v').unwrap_or(version);
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() > 3 || parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    let parsed: Vec<u64> = parts
        .iter()
        .map(|part| {
            part.parse::<u64>()
                .ok()
                .filter(|value| *value <= MAX_SAFE_INTEGER)
        })
        .collect::<Option<Vec<_>>>()?;
    let major = parsed.first()?;
    let minor = parsed.get(1);
    let patch = parsed.get(2);
    let lowest = format!(
        "{major}.{}.{}",
        minor.map(u64::to_string).unwrap_or_else(|| "0".into()),
        patch.map(u64::to_string).unwrap_or_else(|| "0".into())
    );
    let highest = format!(
        "{major}.{}.{}",
        minor
            .map(u64::to_string)
            .unwrap_or_else(|| MAX_SAFE_INTEGER.to_string()),
        patch
            .map(u64::to_string)
            .unwrap_or_else(|| MAX_SAFE_INTEGER.to_string())
    );
    rules
        .iter()
        .find(|rule| {
            rule_covers(rule, &lowest).unwrap_or(false)
                && rule_covers(rule, &highest).unwrap_or(false)
        })
        .cloned()
}

fn load_runtime_rules(file: &str, purl: &str, prefix: &str) -> CoreResult<Vec<Value>> {
    let data = load_data_file(file)?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|rule| {
            rule.get("purl").and_then(Value::as_str) == Some(purl)
                && rule
                    .get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| id.starts_with(prefix))
        })
        .collect())
}

struct SetupEntry {
    value: String,
    line: usize,
    expression: bool,
    combinations: Option<Vec<String>>,
}

enum SetupClass {
    Versions { lowest: String, highest: String },
    Unclassified { reason: String },
}

struct SetupRuntime {
    component: &'static str,
    input: &'static str,
    runtime: &'static str,
    classify: fn(&str) -> SetupClass,
}

fn judge_setup_runtime(
    spec: SetupRuntime,
    versions: Vec<SetupEntry>,
    path: &str,
    rules: &[Value],
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    let SetupRuntime {
        component,
        input,
        runtime,
        classify,
    } = spec;
    for entry in versions {
        let note = matrix_note(entry.combinations.as_deref());
        let mut skip = |reason: String| {
            unclassified.push(DetectorUnclassifiedReference {
                component: component.to_owned(),
                reference: format!("{input}: {}", entry.value),
                reason: format!("{reason}{note}"),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(entry.line as f64),
                    column: None,
                    json_pointer: None,
                },
            });
        };
        if entry.expression {
            skip("the version is an expression, which Offing does not evaluate".to_owned());
            continue;
        }
        let version = classify(&entry.value);
        let (lowest, highest) = match version {
            SetupClass::Unclassified { reason } => {
                skip(reason);
                continue;
            }
            SetupClass::Versions { lowest, highest } => (lowest, highest),
        };
        let covers = |rule: &Value, value: &str| rule_covers(rule, value).unwrap_or(false);
        if let Some(rule) = rules
            .iter()
            .find(|rule| covers(rule, &lowest) && covers(rule, &highest))
        {
            let summary = format!(
                "{path} installs {runtime} {} with {component}{note}. {}",
                entry.value,
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            findings.push(rule_finding(rule, path, entry.line as f64, &summary)?);
        } else if rules
            .iter()
            .any(|rule| covers(rule, &lowest) || covers(rule, &highest))
        {
            skip(format!(
                "\"{}\" is a floating release line that spans supported and unsupported versions",
                entry.value
            ));
        }
    }
    Ok(())
}

fn classify_dotnet(value: &str) -> SetupClass {
    match classify_dotnet_version(value) {
        DotnetVersionClass::Versions { lowest, highest } => {
            SetupClass::Versions { lowest, highest }
        }
        DotnetVersionClass::Unclassified { reason } => SetupClass::Unclassified { reason },
    }
}

fn classify_node(value: &str) -> SetupClass {
    match classify_node_version(value) {
        NodeVersionClass::Versions { lowest, highest } => SetupClass::Versions { lowest, highest },
        NodeVersionClass::Unclassified { reason } => SetupClass::Unclassified { reason },
    }
}

fn dotnet_entries(contents: &str) -> Vec<SetupEntry> {
    setup_dotnet_versions(contents)
        .into_iter()
        .map(|entry| SetupEntry {
            value: entry.value,
            line: entry.line,
            expression: entry.expression,
            combinations: entry.combinations,
        })
        .collect()
}

fn node_entries(contents: &str) -> Vec<SetupEntry> {
    setup_node_versions(contents)
        .into_iter()
        .map(|entry| SetupEntry {
            value: entry.value,
            line: entry.line,
            expression: entry.expression,
            combinations: entry.combinations,
        })
        .collect()
}

/// A SHA-pinned reference that no comment or bundled map could resolve is reported, not judged.
pub fn unresolved_sha_reference(
    reference: &ActionReference,
    path: &str,
) -> Option<DetectorUnclassifiedReference> {
    if !SHA_PATTERN.is_match(&reference.reference) {
        return None;
    }
    Some(DetectorUnclassifiedReference {
        component: reference.action.clone(),
        reference: reference.reference.to_lowercase(),
        reason: if reference.comment.is_some() {
            "invalid-version-comment".into()
        } else {
            "unknown-sha".into()
        },
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(reference.line as f64),
            column: None,
            json_pointer: None,
        },
    })
}

fn version_source_note(source: ResolvedSource, version: &str) -> String {
    match source {
        ResolvedSource::Comment => format!(" ({version} from the trailing comment)"),
        ResolvedSource::Map => format!(" ({version} from the bundled SHA map)"),
        ResolvedSource::Tag => String::new(),
    }
}

pub struct JudgedReference {
    pub rule: Value,
    pub resolved: ResolvedReference,
}

/// The rule one reference falls under.
pub fn judge_reference(
    rules: &[Value],
    reference: &ActionReference,
    shas: Option<&HashMap<String, String>>,
) -> Option<JudgedReference> {
    let resolved = resolve_reference(&reference.reference, reference.comment.as_deref(), shas);
    let rule = match &resolved {
        Some(resolved) => matching_action_rule(rules, &resolved.version),
        None => rules
            .iter()
            .find(|rule| rule.get("vers").and_then(Value::as_str) == Some("vers:semver/*"))
            .cloned(),
    }?;
    Some(JudgedReference {
        rule,
        resolved: resolved.unwrap_or(ResolvedReference {
            version: reference.reference.clone(),
            source: ResolvedSource::Tag,
        }),
    })
}

fn replacement_of(rule: &Value) -> Option<String> {
    if let Some(value) = rule.get("replacement").and_then(Value::as_str) {
        return Some(value.to_owned());
    }
    let successors: Vec<String> = rule
        .get("replacements")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("kind").and_then(Value::as_str) == Some("successor"))
        .filter_map(|item| item.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect();
    if successors.is_empty() {
        None
    } else {
        Some(successors.join(", "))
    }
}

pub fn outdated_action_finding(
    reference: &ActionReference,
    rule: &Value,
    resolved: &ResolvedReference,
    path: &str,
) -> CoreResult<DetectorFinding> {
    let note = version_source_note(resolved.source, &resolved.version);
    let summary = format!(
        "{}@{}{note}: {}",
        reference.action,
        reference.reference,
        rule.get("summary").and_then(Value::as_str).unwrap_or("")
    );
    let mut finding = rule_finding(rule, path, reference.line as f64, &summary)?;
    finding.summary = summary;
    finding.replacement = replacement_of(rule).filter(|value| !value.is_empty());
    Ok(finding)
}

fn judge_action_references(
    contents: &str,
    path: &str,
    rules_by_action: &IndexMap<String, Vec<Value>>,
    sha_registry: &HashMap<String, HashMap<String, String>>,
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    for reference in parse_action_references(contents) {
        let Some(rules) = rules_by_action.get(&reference.action) else {
            continue;
        };
        let shas = sha_registry.get(&reference.action);
        if let Some(judged) = judge_reference(rules, &reference, shas) {
            findings.push(outdated_action_finding(
                &reference,
                &judged.rule,
                &judged.resolved,
                path,
            )?);
        } else if resolve_reference(&reference.reference, reference.comment.as_deref(), shas)
            .is_none()
            && let Some(skipped) = unresolved_sha_reference(&reference, path)
        {
            unclassified.push(skipped);
        }
    }
    Ok(())
}

pub struct GitHubActionsDetector;

impl GitHubActionsDetector {
    pub fn api_version(&self) -> &'static str {
        DETECTOR_API_VERSION
    }
    pub fn version(&self) -> &'static str {
        "8"
    }
    pub fn id(&self) -> &'static str {
        "github-actions"
    }

    pub fn analyze(&self, context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
        let (rules_by_action, runner_rules) = load_registry()?;
        let sha_registry = load_sha_registry()?;
        let workflow_files = find_workflow_files(&context.root)?;
        let node_rules = load_runtime_rules(
            "registry/nodejs.json",
            "pkg:generic/nodejs",
            "nodejs.runtime.",
        )?;
        let node_legacy = node_rules
            .iter()
            .find(|rule| rule.get("id").and_then(Value::as_str) == Some("nodejs.runtime.legacy"))
            .cloned();
        let mut findings = workflow_command_findings(&context.root, node_legacy.as_ref())?;
        let mut unclassified = Vec::new();
        let image_rules: Option<ImageRules> = if workflow_files.is_empty() {
            None
        } else {
            Some(load_image_rules()?)
        };
        let local = follow_local_references(&context.root, &workflow_files)?;
        let mut dotnet_rules: Option<Vec<Value>> = None;
        let mut python_rules: Option<Vec<Value>> = None;
        for file in &local.files {
            let path = &file.path;
            let contents = &file.contents;
            let lower = contents.to_lowercase();
            if lower.contains("setup-dotnet") {
                let rules = match &dotnet_rules {
                    Some(rules) => rules.clone(),
                    None => {
                        let loaded = load_runtime_rules(
                            "registry/dotnet.json",
                            "pkg:generic/dotnet",
                            "dotnet.runtime.",
                        )?;
                        dotnet_rules = Some(loaded.clone());
                        loaded
                    }
                };
                judge_setup_runtime(
                    SetupRuntime {
                        component: "actions/setup-dotnet",
                        input: "dotnet-version",
                        runtime: ".NET",
                        classify: classify_dotnet,
                    },
                    dotnet_entries(contents),
                    path,
                    &rules,
                    &mut findings,
                    &mut unclassified,
                )?;
            }
            if lower.contains("setup-node") {
                judge_setup_runtime(
                    SetupRuntime {
                        component: "actions/setup-node",
                        input: "node-version",
                        runtime: "Node.js",
                        classify: classify_node,
                    },
                    node_entries(contents),
                    path,
                    &node_rules,
                    &mut findings,
                    &mut unclassified,
                )?;
            }
            if lower.contains("setup-python") {
                let rules = match &python_rules {
                    Some(rules) => rules.clone(),
                    None => {
                        let loaded = load_runtime_rules(
                            "registry/python.json",
                            "pkg:generic/python",
                            "python.runtime.",
                        )?;
                        python_rules = Some(loaded.clone());
                        loaded
                    }
                };
                judge_setup_python(contents, path, &rules, &mut findings, &mut unclassified)?;
            }
            judge_setup_actions(contents, path, &mut findings, &mut unclassified)?;
            judge_runners(
                contents,
                path,
                &runner_rules,
                &mut findings,
                &mut unclassified,
            )?;
            if let Some(image_rules) = &image_rules {
                judge_job_images(
                    contents,
                    path,
                    image_rules,
                    &mut findings,
                    &mut unclassified,
                )?;
                judge_run_steps(
                    contents,
                    path,
                    image_rules,
                    &mut findings,
                    &mut unclassified,
                )?;
            }
            judge_action_references(
                contents,
                path,
                &rules_by_action,
                &sha_registry,
                &mut findings,
                &mut unclassified,
            )?;
        }
        with_local_paths(&mut findings, &local.chains);
        unclassified.extend(local.unclassified);
        let _ = (locale_compare("a", "b"), Map::new());
        Ok(DetectorAnalysis {
            findings,
            unclassified,
        })
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        Ok(self.analyze(context)?.findings)
    }

    pub fn inputs(&self) -> Value {
        serde_json::json!({
            "directories": [".github/workflows"],
            "fileNames": ["action.yml", "action.yaml"],
        })
    }
}

pub fn github_actions_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    GitHubActionsDetector.analyze(context)
}
