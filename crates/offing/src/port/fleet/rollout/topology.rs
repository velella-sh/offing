//! Port of `src/fleet/rollout/topology.ts`.

use std::collections::BTreeSet;

use indexmap::IndexMap;
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::port::detectors::github_actions_matrix::{
    Document, Node, NodeKind, ScalarValue, key_text, map_get, parse_document,
};
use crate::port::required::CoreResult;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WorkflowLocation {
    pub repository: String,
    pub commit: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CallLocation {
    pub repository: String,
    pub commit: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inputs(pub Vec<(String, String)>);

impl Inputs {
    fn get(&self, key: &str) -> Option<&String> {
        self.0
            .iter()
            .find_map(|(name, value)| (name == key).then_some(value))
    }

    fn set(&mut self, key: String, value: String) {
        if let Some(entry) = self.0.iter_mut().find(|(name, _)| *name == key) {
            entry.1 = value;
        } else {
            self.0.push((key, value));
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeUse {
    pub uses: String,
    pub inputs: Inputs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workflow {
    pub standalone: bool,
    pub callable: bool,
    pub defaults: Inputs,
    pub actions: Vec<NodeUse>,
    pub calls: Vec<NodeUse>,
}

pub type WorkflowTree = IndexMap<String, Option<Workflow>>;

pub trait TopologyReader {
    fn read(&self, location: &WorkflowLocation) -> CoreResult<Option<WorkflowTree>>;
    /// Outer `None` means no resolver is available; `Some(None)` means it refused or failed.
    fn resolve_ref(&self, repository: &str, reference: &str) -> Option<Option<String>>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Installation {
    pub source: CallLocation,
    #[serde(rename = "actionPin")]
    pub action_pin: String,
    pub policy: Map<String, Value>,
    pub via: Vec<CallLocation>,
    #[serde(rename = "movingReference")]
    pub moving_reference: bool,
}

#[derive(Clone, Debug)]
pub struct Topology {
    pub installations: Vec<Installation>,
    pub issues: BTreeSet<String>,
    remaining_calls: usize,
}

fn workflow_path_regex() -> Regex {
    Regex::new(r"(?i)^\.github/workflows/[^/]+\.ya?ml$").expect("valid workflow path regex")
}

pub fn workflow_path(path: &str) -> bool {
    workflow_path_regex().is_match(path)
}

fn map_entry<'a>(document: &'a Document, node: &'a Node, key: &str) -> Option<&'a Node> {
    if let Some(value) = map_get(node, key) {
        return Some(value);
    }
    let entries = node.map_entries()?;
    entries
        .iter()
        .find_map(|entry| (key_text(&entry.key) == key).then_some(&entry.value))
        .or_else(|| {
            let _ = document;
            None
        })
}

fn map_lookup<'a>(document: &'a Document, value: Option<&'a Node>, key: &str) -> Option<&'a Node> {
    let node = value?;
    if !node.is_map() {
        return None;
    }
    map_entry(document, node, key)
}

fn scalar_string(node: &Node) -> Option<String> {
    match &node.kind {
        NodeKind::Scalar(scalar) => match &scalar.value {
            ScalarValue::String(text) => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn inputs_from_map(document: &Document, value: Option<&Node>, defaults: bool) -> Inputs {
    let Some(node) = value else {
        return Inputs::default();
    };
    let Some(entries) = node.map_entries() else {
        return Inputs::default();
    };
    let mut inputs = Inputs::default();
    for entry in entries {
        let Some(key) = scalar_string(&entry.key) else {
            continue;
        };
        let input = if defaults {
            map_lookup(document, Some(&entry.value), "default")
        } else {
            Some(&entry.value)
        };
        if let Some(input) = input
            && let Some(text) = scalar_string(input)
        {
            inputs.set(key, text);
        }
    }
    inputs
}

fn uses_from(document: &Document, value: &Node) -> Vec<NodeUse> {
    let Some(reference) = map_lookup(document, Some(value), "uses") else {
        return Vec::new();
    };
    let Some(uses) = scalar_string(reference) else {
        return Vec::new();
    };
    vec![NodeUse {
        uses,
        inputs: inputs_from_map(document, map_lookup(document, Some(value), "with"), false),
    }]
}

fn events(_document: &Document, value: Option<&Node>) -> Vec<String> {
    let Some(node) = value else {
        return Vec::new();
    };
    match &node.kind {
        NodeKind::Map(entries) => entries
            .iter()
            .filter_map(|entry| scalar_string(&entry.key))
            .collect(),
        NodeKind::Seq(items) => items.iter().filter_map(scalar_string).collect(),
        NodeKind::Scalar(scalar) => match &scalar.value {
            ScalarValue::String(text) => vec![text.clone()],
            _ => Vec::new(),
        },
        NodeKind::Alias(_) => Vec::new(),
    }
}

fn contains_alias(node: &Node) -> bool {
    match &node.kind {
        NodeKind::Alias(_) => true,
        NodeKind::Map(entries) => entries
            .iter()
            .any(|entry| contains_alias(&entry.key) || contains_alias(&entry.value)),
        NodeKind::Seq(items) => items.iter().any(contains_alias),
        NodeKind::Scalar(_) => false,
    }
}

/// ```typescript
/// parseRolloutWorkflow(source: string): Workflow | null
/// ```
pub fn parse_rollout_workflow(source: &str) -> Option<Workflow> {
    let document = parse_document(source)?;
    if contains_alias(&document.contents) {
        return None;
    }
    let jobs_node = map_lookup(&document, Some(&document.contents), "jobs");
    let jobs = jobs_node?;
    let job_entries = jobs.map_entries()?;
    let on = map_lookup(&document, Some(&document.contents), "on");
    let triggers = events(&document, on);
    if triggers.is_empty() {
        return None;
    }
    let workflow_call = map_lookup(&document, on, "workflow_call");
    let defaults = inputs_from_map(
        &document,
        map_lookup(&document, workflow_call, "inputs"),
        true,
    );
    let mut actions = Vec::new();
    let mut calls = Vec::new();
    for entry in job_entries {
        let job = &entry.value;
        if let Some(steps) = map_lookup(&document, Some(job), "steps")
            && let Some(items) = steps.seq_items()
        {
            for step in items {
                actions.extend(uses_from(&document, step));
            }
        }
        calls.extend(uses_from(&document, job));
    }
    Some(Workflow {
        standalone: triggers.iter().any(|trigger| trigger != "workflow_call"),
        callable: triggers.iter().any(|trigger| trigger == "workflow_call"),
        defaults,
        actions,
        calls,
    })
}

fn target(reference: &str, source: &CallLocation) -> Option<CallLocation> {
    if let Some(rest) = reference.strip_prefix("./")
        && workflow_path(rest)
    {
        let mut location = source.clone();
        location.path = rest.to_owned();
        return Some(location);
    }
    let pattern = Regex::new(
        r"(?i)^([a-z0-9][a-z0-9-]*/[a-z0-9_.-]+)/(\.github/workflows/[^@]+)@([a-z0-9][a-z0-9/_.-]*)$",
    )
    .ok()?;
    let captures = pattern.captures(reference)?;
    let repository = captures.get(1)?.as_str().to_lowercase();
    let path = captures.get(2)?.as_str().to_owned();
    let reference = captures.get(3)?.as_str().to_owned();
    if !workflow_path(&path) {
        return None;
    }
    let commit_pattern = Regex::new(r"(?i)^[a-f0-9]{40}$").ok()?;
    if commit_pattern.is_match(&reference) {
        Some(CallLocation {
            repository,
            commit: reference.to_lowercase(),
            path,
            reference: None,
        })
    } else {
        Some(CallLocation {
            repository,
            commit: String::new(),
            path,
            reference: Some(reference),
        })
    }
}

fn resolve_inputs(values: &Inputs, inherited: &Inputs) -> Inputs {
    let pattern =
        Regex::new(r"(?i)^\$\{\{\s*inputs\.([a-z0-9_-]+)\s*\}\}$").expect("valid input regex");
    let mut resolved = Inputs::default();
    for (key, value) in &values.0 {
        let mapped = match pattern.captures(value).and_then(|captures| captures.get(1)) {
            Some(input) => inherited
                .get(input.as_str())
                .cloned()
                .unwrap_or_else(|| value.clone()),
            None => value.clone(),
        };
        resolved.set(key.clone(), mapped);
    }
    resolved
}

const POLICY_KEYS: [&str; 5] = ["mode", "fail-on-severity", "baseline", "path", "paths"];

fn record_installations(
    workflow: &Workflow,
    source: &CallLocation,
    inputs: &Inputs,
    via: &[CallLocation],
) -> Vec<Installation> {
    let action_pattern =
        Regex::new(r"(?i)^velella-sh/offing@([a-z0-9][a-z0-9/_.-]*)$").expect("valid action regex");
    let mut installations = Vec::new();
    for step in &workflow.actions {
        let Some(action_pin) = action_pattern
            .captures(&step.uses)
            .and_then(|captures| captures.get(1))
            .map(|value| value.as_str().to_owned())
        else {
            continue;
        };
        let policy = resolve_inputs(&step.inputs, inputs);
        let mut policy_map = Map::new();
        for (key, value) in policy.0 {
            if POLICY_KEYS.contains(&key.as_str()) {
                policy_map.insert(key, Value::String(value));
            }
        }
        let moving_reference = via
            .iter()
            .chain(std::iter::once(source))
            .any(|location| location.reference.is_some());
        installations.push(Installation {
            source: source.clone(),
            action_pin,
            policy: policy_map,
            via: via.to_vec(),
            moving_reference,
        });
    }
    installations
}

/// ```typescript
/// workflowKey({ repository, commit, path }: WorkflowLocation): string
/// ```
pub fn workflow_key(location: &WorkflowLocation) -> String {
    format!(
        "{}@{}:{}",
        location.repository, location.commit, location.path
    )
}

fn call_key(location: &CallLocation) -> String {
    format!(
        "{}@{}:{}",
        location.repository, location.commit, location.path
    )
}

fn pinned_target(
    call: &NodeUse,
    source: &CallLocation,
    reader: &dyn TopologyReader,
    topology: &mut Topology,
) -> Option<CallLocation> {
    let Some(location) = target(&call.uses, source) else {
        topology.issues.insert("unsupported-ref".into());
        return None;
    };
    let Some(reference) = location.reference.clone() else {
        return Some(location);
    };
    let resolved = reader.resolve_ref(&location.repository, &reference);
    let Some(resolved) = resolved else {
        topology.issues.insert("unsupported-ref".into());
        return None;
    };
    let Some(commit) = resolved.filter(|commit| !commit.is_empty()) else {
        topology.issues.insert("inaccessible".into());
        return None;
    };
    Some(CallLocation { commit, ..location })
}

fn follow(
    call: &NodeUse,
    source: &CallLocation,
    inputs: &Inputs,
    via: &[CallLocation],
    reader: &dyn TopologyReader,
    max_depth: f64,
    topology: &mut Topology,
) -> CoreResult<()> {
    if topology.remaining_calls == 0 {
        topology.issues.insert("call-limit".into());
        return Ok(());
    }
    topology.remaining_calls -= 1;
    if via.len() as f64 >= max_depth {
        topology.issues.insert("depth-limit".into());
        return Ok(());
    }
    let Some(location) = pinned_target(call, source, reader, topology) else {
        return Ok(());
    };
    let mut chain = via.to_vec();
    chain.push(source.clone());
    if chain
        .iter()
        .any(|entry| call_key(entry) == call_key(&location))
    {
        topology.issues.insert("cycle".into());
        return Ok(());
    }
    let location_workflow = WorkflowLocation {
        repository: location.repository.clone(),
        commit: location.commit.clone(),
        path: location.path.clone(),
    };
    let tree = reader.read(&location_workflow)?;
    let workflow = match tree.as_ref() {
        None => {
            topology.issues.insert("inaccessible".into());
            return Ok(());
        }
        Some(tree) => match tree.get(&location.path) {
            None => {
                topology.issues.insert("missing-workflow".into());
                return Ok(());
            }
            Some(None) => {
                topology.issues.insert("invalid-workflow".into());
                return Ok(());
            }
            Some(Some(workflow)) if !workflow.callable => {
                topology.issues.insert("invalid-workflow".into());
                return Ok(());
            }
            Some(Some(workflow)) => workflow,
        },
    };
    trace(
        workflow,
        &location,
        &resolve_inputs(&call.inputs, inputs),
        &chain,
        reader,
        max_depth,
        topology,
    )
}

#[allow(clippy::too_many_arguments)]
fn trace(
    workflow: &Workflow,
    location: &CallLocation,
    values: &Inputs,
    via: &[CallLocation],
    reader: &dyn TopologyReader,
    max_depth: f64,
    topology: &mut Topology,
) -> CoreResult<()> {
    let mut inputs = workflow.defaults.clone();
    for (key, value) in &values.0 {
        inputs.set(key.clone(), value.clone());
    }
    topology
        .installations
        .extend(record_installations(workflow, location, &inputs, via));
    for call in &workflow.calls {
        follow(call, location, &inputs, via, reader, max_depth, topology)?;
    }
    Ok(())
}

/// ```typescript
/// resolveTopology(root: Omit<WorkflowLocation, "path">, tree: WorkflowTree, reader: TopologyReader, maxDepth: number): Promise<Topology>
/// ```
pub fn resolve_topology(
    root: &WorkflowLocation,
    tree: &WorkflowTree,
    reader: &dyn TopologyReader,
    max_depth: f64,
) -> CoreResult<Topology> {
    let mut topology = Topology {
        installations: Vec::new(),
        issues: BTreeSet::new(),
        remaining_calls: 512,
    };
    for (path, workflow) in tree {
        if workflow.is_none() {
            topology.issues.insert("invalid-workflow".into());
        }
        if let Some(workflow) = workflow
            && workflow.standalone
        {
            let location = CallLocation {
                repository: root.repository.clone(),
                commit: root.commit.clone(),
                path: path.clone(),
                reference: None,
            };
            trace(
                workflow,
                &location,
                &Inputs::default(),
                &[],
                reader,
                max_depth,
                &mut topology,
            )?;
        }
    }
    Ok(topology)
}
