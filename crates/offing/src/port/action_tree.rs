//! Port of `src/action-tree.ts`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::port::cache_paths::default_scan_cache_directory;
use crate::port::detectors::github_actions::{
    ActionReference, GitHubActionsDetector, action_rule_index, find_workflow_files,
    judge_reference, load_sha_registry, load_sha_registry_with, outdated_action_finding,
    parse_action_references,
};
use crate::port::detectors::github_actions_local::follow_local_references;
use crate::port::detectors::github_actions_matrix::{map_get, parse_document, to_js};
use crate::port::detectors::github_actions_reference::SHA_PATTERN;
use crate::port::detectors::github_actions_runtime::action_runtime_finding;
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError, js_number, js_string};
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
};

const MAX_DEPTH: usize = 10;
const MAX_ACTIONS: usize = 200;

/// The GitHub API boundary injected by the caller. Production wiring lands after the package gates.
pub trait ActionTreeApi {
    fn api_get(&mut self, path: &str) -> CoreResult<Option<Value>>;
}

#[derive(Clone, Debug, Default)]
pub struct ActionTreeSource {
    pub no_cache: bool,
    pub cache_directory: Option<String>,
}

impl ActionTreeSource {
    pub fn new(cache_directory: Option<&str>, no_cache: bool) -> Self {
        Self {
            no_cache,
            cache_directory: cache_directory.map(str::to_owned),
        }
    }
}

#[derive(Clone, Debug)]
enum TreeError {
    NotFollowed(String),
    Fatal(JsError),
}

impl From<JsError> for TreeError {
    fn from(error: JsError) -> Self {
        TreeError::Fatal(error)
    }
}

fn valid_segment(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
}

fn valid_ref(value: &str) -> bool {
    !value.is_empty()
        && !value.contains("..")
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '/' | '+' | '-'))
}

fn process_env() -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

fn default_cache_directory() -> CoreResult<String> {
    default_scan_cache_directory(Some(&process_env()))
}

fn base64_decode(text: &str) -> Vec<u8> {
    let mut values = Vec::new();
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        };
        if let Some(value) = value {
            values.push(value);
        }
    }
    let mut output = Vec::new();
    let mut index = 0usize;
    while index + 4 <= values.len() {
        let a = values[index];
        let b = values[index + 1];
        let c = values[index + 2];
        let d = values[index + 3];
        output.push((a << 2) | (b >> 4));
        output.push((b << 4) | (c >> 2));
        output.push((c << 6) | d);
        index += 4;
    }
    let remaining = values.len() - index;
    if remaining >= 2 {
        let a = values[index];
        let b = values[index + 1];
        output.push((a << 2) | (b >> 4));
        if remaining == 3 {
            let c = values[index + 2];
            output.push((b << 4) | (c >> 2));
        }
    }
    output
}

fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn join_path(left: &str, right: &str) -> String {
    if left.is_empty() {
        right.to_owned()
    } else if left.ends_with('/') {
        format!("{left}{right}")
    } else {
        format!("{left}/{right}")
    }
}

fn commit(
    api: &mut dyn ActionTreeApi,
    _source: &ActionTreeSource,
    repository: &str,
    ref_name: &str,
) -> Result<String, TreeError> {
    if SHA_PATTERN.is_match(ref_name) {
        return Ok(ref_name.to_lowercase());
    }
    let response = api.api_get(&format!("/repos/{repository}/commits/{ref_name}"))?;
    let Some(sha) = response
        .as_ref()
        .and_then(|value| value.get("sha"))
        .and_then(Value::as_str)
    else {
        return Err(TreeError::NotFollowed(
            "the ref names no readable commit".into(),
        ));
    };
    if !SHA_PATTERN.is_match(sha) {
        return Err(TreeError::NotFollowed(
            "the ref names no readable commit".into(),
        ));
    }
    Ok(sha.to_owned())
}

fn download(
    api: &mut dyn ActionTreeApi,
    source: &ActionTreeSource,
    repository: &str,
    folder: &[String],
    sha: &str,
) -> Result<String, TreeError> {
    let base = match &source.cache_directory {
        Some(directory) => directory.clone(),
        None => default_cache_directory()?,
    };
    let directory = join_path(&base, "action-tree");
    let mut key_parts = vec![repository.to_owned()];
    key_parts.extend(folder.iter().cloned());
    key_parts.push(sha.to_owned());
    let entry = join_path(&directory, &sha256_hex(&key_parts.join("/")));
    if !source.no_cache
        && let Ok(cached) = std::fs::read_to_string(&entry)
    {
        return Ok(cached);
    }
    for name in ["action.yml", "action.yaml"] {
        let mut parts = folder.to_vec();
        parts.push(name.to_owned());
        let file = api.api_get(&format!(
            "/repos/{repository}/contents/{}?ref={sha}",
            parts.join("/")
        ))?;
        let Some(content) = file
            .as_ref()
            .and_then(|value| value.get("content"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let text = String::from_utf8_lossy(&base64_decode(content)).into_owned();
        let _ = std::fs::create_dir_all(&directory).and_then(|_| std::fs::write(&entry, &text));
        return Ok(text);
    }
    Err(TreeError::NotFollowed("no readable action.yml".into()))
}

struct MetadataReader<'a> {
    api: &'a mut dyn ActionTreeApi,
    source: &'a ActionTreeSource,
    commits: HashMap<String, Result<String, TreeError>>,
    files: HashMap<String, Result<String, TreeError>>,
}

impl MetadataReader<'_> {
    fn read(&mut self, reference: &ActionReference) -> Result<(String, String), TreeError> {
        let mut parts = reference.action.split('/');
        let owner = parts.next().unwrap_or("");
        let repo = parts.next().unwrap_or("");
        let folder: Vec<String> = parts.map(str::to_owned).collect();
        if !valid_segment(owner)
            || !valid_segment(repo)
            || !folder.iter().all(|part| valid_segment(part))
            || !valid_ref(&reference.reference)
        {
            return Err(TreeError::NotFollowed(
                "not an action reference Offing can request".into(),
            ));
        }
        if folder.last().is_some_and(|name| {
            name.to_lowercase().ends_with(".yml") || name.to_lowercase().ends_with(".yaml")
        }) {
            return Err(TreeError::NotFollowed(
                "reusable workflows are not followed".into(),
            ));
        }
        let repository = format!("{owner}/{repo}");
        let commit_key = format!("{repository}@{}", reference.reference);
        if !self.commits.contains_key(&commit_key) {
            let result = commit(self.api, self.source, &repository, &reference.reference);
            self.commits.insert(commit_key.clone(), result);
        }
        let sha = self.commits[&commit_key].clone()?;
        let mut key_parts = vec![repository.clone()];
        key_parts.extend(folder.iter().cloned());
        key_parts.push(sha.clone());
        let key = key_parts.join("/");
        if !self.files.contains_key(&key) && self.files.len() >= MAX_ACTIONS {
            return Err(TreeError::NotFollowed(format!(
                "the limit of {MAX_ACTIONS} actions was reached"
            )));
        }
        if !self.files.contains_key(&key) {
            let result = download(self.api, self.source, &repository, &folder, &sha);
            self.files.insert(key.clone(), result);
        }
        let text = self.files[&key].clone()?;
        Ok((key, text))
    }
}

fn runs_using(text: &str) -> Result<Option<Value>, TreeError> {
    let Some(document) = parse_document(text) else {
        return Err(TreeError::NotFollowed(
            "action.yml is not readable YAML".into(),
        ));
    };
    if !document.contents.is_map() {
        return Ok(None);
    }
    let Some(runs) = map_get(&document.contents, "runs") else {
        return Ok(None);
    };
    if !runs.is_map() {
        return Ok(None);
    }
    let Some(using) = map_get(runs, "using") else {
        return Ok(None);
    };
    Ok(Some(to_js(&document, using)))
}

fn runs_using_text(text: &str) -> String {
    match runs_using(text) {
        Ok(Some(value)) => js_string(Some(&value)),
        Ok(None) => "undefined".into(),
        Err(TreeError::NotFollowed(_)) => "undefined".into(),
        Err(TreeError::Fatal(error)) => {
            let _ = error;
            "undefined".into()
        }
    }
}

fn parse_rules() -> CoreResult<Rules> {
    let actions_data = load_data_file("registry/github-actions.json")?;
    let rules: Vec<Value> = actions_data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let shas = load_sha_registry()?;
    let node_data = load_data_file("registry/nodejs.json")?;
    let node_legacy = node_data
        .get("rules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|rule| rule.get("id").and_then(Value::as_str) == Some("nodejs.runtime.legacy"))
        .cloned();
    Ok(Rules {
        actions: action_rule_index(&rules),
        all: rules,
        shas,
        node_legacy,
    })
}

pub struct Rules {
    pub actions: indexmap::IndexMap<String, Vec<Value>>,
    pub all: Vec<Value>,
    pub shas: HashMap<String, HashMap<String, String>>,
    pub node_legacy: Option<Value>,
}

#[derive(Clone, Debug)]
struct Step {
    reference: ActionReference,
    chain: Vec<String>,
    prefix: Vec<String>,
    path: String,
    line: usize,
}

fn outdated_nested(step: &Step, rules: &Rules) -> CoreResult<Option<DetectorFinding>> {
    let own = if step.chain.len() > 1 {
        rules.actions.get(&step.reference.action)
    } else {
        None
    };
    let Some(own) = own else {
        return Ok(None);
    };
    let shas = rules.shas.get(&step.reference.action);
    let Some(judged) = judge_reference(own, &step.reference, shas) else {
        return Ok(None);
    };
    let mut finding = outdated_action_finding(
        &ActionReference {
            line: step.line,
            ..step.reference.clone()
        },
        &judged.rule,
        &judged.resolved,
        &step.path,
    )?;
    finding.id = format!("{}:{}", finding.id, step.chain.join(" > "));
    let mut dependency_path = step.prefix.clone();
    dependency_path.extend(step.chain.clone());
    finding.dependency_path = Some(dependency_path);
    Ok(Some(finding))
}

fn retired_runtime(step: &Step, text: &str, rules: &Rules) -> CoreResult<Option<DetectorFinding>> {
    let runtime = action_runtime_finding(text, &step.path, rules.node_legacy.as_ref(), &rules.all)?;
    let Some(mut runtime) = runtime else {
        return Ok(None);
    };
    runtime.id = format!(
        "{}:{}:{}:{}",
        runtime.rule_id,
        step.path,
        step.line,
        step.chain.join(" > ")
    );
    runtime.summary = format!(
        "{}@{} runs on the retired GitHub Actions JavaScript runtime {}.",
        step.reference.action,
        step.reference.reference,
        runs_using_text(text)
    );
    runtime.location = crate::types::SourceLocation {
        path: step.path.clone(),
        line: Some(step.line as f64),
        column: None,
        json_pointer: None,
    };
    let mut dependency_path = step.prefix.clone();
    dependency_path.extend(step.chain.clone());
    runtime.dependency_path = Some(dependency_path);
    Ok(Some(runtime))
}

fn not_followed(step: &Step, reason: &str) -> DetectorUnclassifiedReference {
    DetectorUnclassifiedReference {
        component: step.reference.action.clone(),
        reference: step.reference.reference.clone(),
        reason: if step.chain.len() > 1 {
            format!("{reason} (used through {})", step.chain.join(" > "))
        } else {
            reason.to_owned()
        },
        location: crate::types::SourceLocation {
            path: step.path.clone(),
            line: Some(step.line as f64),
            column: None,
            json_pointer: None,
        },
    }
}

fn children(step: &Step, text: &str, tree: &mut Tree) -> Result<Vec<Step>, TreeError> {
    let using = runs_using(text)?;
    if using.as_ref().and_then(Value::as_str) != Some("composite") {
        return Ok(Vec::new());
    }
    let next = parse_action_references(text);
    if !next.is_empty() && step.chain.len() > MAX_DEPTH {
        tree.unclassified.push(not_followed(
            step,
            &format!("its actions are nested more than {MAX_DEPTH} deep"),
        ));
        return Ok(Vec::new());
    }
    Ok(next
        .into_iter()
        .map(|reference| {
            let mut chain = step.chain.clone();
            chain.push(format!("{}@{}", reference.action, reference.reference));
            Step {
                reference,
                chain,
                prefix: step.prefix.clone(),
                path: step.path.clone(),
                line: step.line,
            }
        })
        .collect())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tree {
    pub findings: Vec<DetectorFinding>,
    pub unclassified: Vec<DetectorUnclassifiedReference>,
}

fn walk(
    first: Step,
    judged: bool,
    reader: &mut MetadataReader<'_>,
    rules: &Rules,
    tree: &mut Tree,
) -> CoreResult<()> {
    let mut seen = HashSet::new();
    let mut queue: VecDeque<Step> = VecDeque::new();
    queue.push_back(first);
    while let Some(step) = queue.pop_front() {
        let outdated = outdated_nested(&step, rules)?;
        let is_outdated = outdated.is_some();
        if let Some(outdated) = outdated {
            tree.findings.push(outdated);
        }
        match reader.read(&step.reference) {
            Ok((key, text)) => {
                if seen.contains(&key) {
                    continue;
                }
                seen.insert(key);
                let flagged = is_outdated || (judged && step.chain.len() == 1);
                if !flagged && let Some(runtime) = retired_runtime(&step, &text, rules)? {
                    tree.findings.push(runtime);
                }
                match children(&step, &text, tree) {
                    Ok(next) => queue.extend(next),
                    Err(TreeError::NotFollowed(reason)) => {
                        tree.unclassified.push(not_followed(&step, &reason));
                    }
                    Err(TreeError::Fatal(error)) => return Err(error),
                }
            }
            Err(TreeError::NotFollowed(reason)) => {
                tree.unclassified.push(not_followed(&step, &reason));
            }
            Err(TreeError::Fatal(error)) => return Err(error),
        }
    }
    Ok(())
}

/// Follows every action a workflow or local action uses into the actions it uses.
pub fn action_tree(
    context: &DetectorContext,
    source: &ActionTreeSource,
    api: &mut dyn ActionTreeApi,
    direct: &[DetectorFinding],
) -> CoreResult<Tree> {
    let rules = parse_rules()?;
    let workflows = find_workflow_files(&context.root)?;
    let mut reader = MetadataReader {
        api,
        source,
        commits: HashMap::new(),
        files: HashMap::new(),
    };
    let judged: HashSet<String> = direct
        .iter()
        .map(|finding| {
            format!(
                "{}:{}",
                finding.location.path,
                finding.location.line.unwrap_or(0.0) as i64
            )
        })
        .collect();
    let mut tree = Tree::default();
    let local = follow_local_references(&context.root, &workflows)?;
    for file in &local.files {
        let prefix = local.chains.get(&file.path).cloned().unwrap_or_default();
        for reference in parse_action_references(&file.contents) {
            let step = Step {
                chain: vec![format!("{}@{}", reference.action, reference.reference)],
                prefix: prefix.clone(),
                path: file.path.clone(),
                line: reference.line,
                reference,
            };
            let is_judged = judged.contains(&format!("{}:{}", step.path, step.line));
            walk(step, is_judged, &mut reader, &rules, &mut tree)?;
        }
    }
    Ok(tree)
}

pub fn action_tree_detector_analyze(
    base: &GitHubActionsDetector,
    context: &DetectorContext,
    source: &ActionTreeSource,
    api: &mut dyn ActionTreeApi,
) -> CoreResult<DetectorAnalysis> {
    let own = base.analyze(context)?;
    let tree = action_tree(context, source, api, &own.findings)?;
    let mut findings = own.findings;
    findings.extend(tree.findings);
    let mut unclassified = own.unclassified;
    unclassified.extend(tree.unclassified);
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn action_tree_detector_scan(
    base: &GitHubActionsDetector,
    context: &DetectorContext,
    source: &ActionTreeSource,
    api: &mut dyn ActionTreeApi,
) -> CoreResult<Vec<DetectorFinding>> {
    let _ = (source, api);
    base.scan(context)
}

#[allow(dead_code)]
fn _helpers() {
    static _NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new("^$").unwrap());
    let _ = js_number(0.0);
    let _ = load_sha_registry_with(|_| Ok(Value::Null));
    let _ = PathBuf::new();
}
