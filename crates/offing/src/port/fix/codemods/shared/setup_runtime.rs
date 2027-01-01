//! Port of `src/fix/codemods/shared/setup-runtime.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::detectors::github_actions_node::{
    NodeVersionClass, SetupRuntime, classify_node_version,
};
use crate::port::detectors::special_support::js_space_pattern;
use crate::port::ebb_data::load_data_file;
use crate::port::fix::codemods::shared::edits::{Edit, slice_utf16};
use crate::port::fix::codemods::shared::yaml::{self, LineCounter, Node};
use crate::port::required::{CoreResult, js_trim};
use crate::port::runtime_lines::{line_supported, runtime_schedule};
use crate::types::{Finding, ScanResult};
use velella_ebb::vers::vers_contains_str;

const RULE_PREFIX_NODE: &str = "nodejs.runtime.";
const RULE_PREFIX_PYTHON: &str = "python.runtime.";
static PYTHON_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+\.[0-9]+)(?:\.[0-9]+)?$").unwrap());
static MATRIX_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    let space = js_space_pattern(r"\s");
    Regex::new(&r"^\$\{\{SPACE*matrix\.([A-Za-z0-9_-]+)SPACE*\}\}$".replace("SPACE", &space))
        .unwrap()
});

#[derive(Clone, Debug)]
struct VersionStatus {
    line: Option<String>,
    ended: bool,
}

/// The deferred `runtimeTarget` surface from `src/fix/runtime-pins.ts`.
pub trait RuntimeTarget {
    fn target(&mut self, runtime: SetupRuntime, value: &str) -> CoreResult<Option<String>>;
    fn held(&self, runtime: SetupRuntime) -> Option<String>;
}

pub fn is_setup_runtime_finding(finding: &Finding) -> bool {
    finding.detector == "github-actions"
        && (finding.rule_id.starts_with(RULE_PREFIX_NODE)
            || finding.rule_id.starts_with(RULE_PREFIX_PYTHON))
}

fn rule_prefix(runtime: SetupRuntime) -> &'static str {
    match runtime {
        SetupRuntime::Node => RULE_PREFIX_NODE,
        SetupRuntime::Python => RULE_PREFIX_PYTHON,
    }
}

fn runtime_schedule_key(runtime: SetupRuntime) -> &'static str {
    match runtime {
        SetupRuntime::Node => "node",
        SetupRuntime::Python => "python",
    }
}

#[derive(Clone, Debug)]
struct WorkflowInput {
    version: Node,
    list: Option<Node>,
    restrictions: bool,
}

struct SetupRuntimeInputs {
    lines: LineCounter,
    inputs: Vec<WorkflowInput>,
    anchored: bool,
}

fn job_matrix(job: &Node) -> Option<&Node> {
    let strategy = job.map_get("strategy")?;
    if !strategy.is_map() {
        return None;
    }
    let matrix = strategy.map_get("matrix")?;
    matrix.is_map().then_some(matrix)
}

fn matrix_list<'a>(job: &'a Node, version: &Node) -> Option<&'a Node> {
    let scalar = version.scalar()?;
    let raw = match &scalar.value {
        yaml::ScalarValue::String(text) => text.as_str(),
        _ => return None,
    };
    let key = MATRIX_REFERENCE
        .captures(js_trim(raw))
        .and_then(|captured| captured.get(1))
        .map(|m| m.as_str().to_owned())?;
    let matrix = job_matrix(job)?;
    let list = matrix.map_get(&key)?;
    list.is_seq().then_some(list)
}

fn setup_runtime_input(step: &Node, runtime: SetupRuntime) -> Option<Node> {
    if !step.is_map() {
        return None;
    }
    let uses = step.map_get("uses")?.scalar_string()?;
    let prefix = match runtime {
        SetupRuntime::Node => "actions/setup-node@",
        SetupRuntime::Python => "actions/setup-python@",
    };
    if !uses.to_lowercase().starts_with(prefix) {
        return None;
    }
    let key = match runtime {
        SetupRuntime::Node => "node-version",
        SetupRuntime::Python => "python-version",
    };
    let inputs = step.map_get("with")?;
    if !inputs.is_map() {
        return None;
    }
    let version = inputs.map_get(key)?;
    version.is_scalar().then(|| version.clone())
}

fn setup_runtime_inputs(contents: &str, runtime: SetupRuntime) -> SetupRuntimeInputs {
    let lines = LineCounter::new(contents);
    let document = yaml::parse_document(contents);
    let mut inputs = Vec::new();
    let Some(root) = document.contents.as_ref().filter(|_| !document.errors) else {
        return SetupRuntimeInputs {
            lines,
            inputs,
            anchored: false,
        };
    };
    if !root.is_map() {
        return SetupRuntimeInputs {
            lines,
            inputs,
            anchored: false,
        };
    }
    let mut jobs_nodes: Vec<Node> = Vec::new();
    if let Some(jobs) = root.map_get("jobs").filter(|node| node.is_map()) {
        for pair in jobs.map_entries().unwrap_or(&[]) {
            if pair.value.is_map() {
                jobs_nodes.push(pair.value.clone());
            }
        }
    } else if let Some(runs) = root.map_get("runs").filter(|node| node.is_map())
        && runs.map_get("using").and_then(Node::scalar_string) == Some("composite")
    {
        jobs_nodes.push(runs.clone());
    }
    for job in &jobs_nodes {
        let Some(steps) = job.map_get("steps").filter(|node| node.is_seq()) else {
            continue;
        };
        let restrictions = job_matrix(job)
            .is_some_and(|matrix| matrix.map_has("include") || matrix.map_has("exclude"));
        for step in steps.seq_items().unwrap_or(&[]) {
            let Some(version) = setup_runtime_input(step, runtime) else {
                continue;
            };
            let list = matrix_list(job, &version).cloned();
            inputs.push(WorkflowInput {
                version,
                list,
                restrictions,
            });
        }
    }
    let anchored = document.is_anchored();
    SetupRuntimeInputs {
        lines,
        inputs,
        anchored,
    }
}

fn rules_for(runtime: SetupRuntime, day: &str) -> CoreResult<Vec<Value>> {
    let path = match runtime {
        SetupRuntime::Node => "registry/nodejs.json",
        SetupRuntime::Python => "registry/python.json",
    };
    let document = load_data_file(path)?;
    let prefix = rule_prefix(runtime);
    Ok(document
        .get("rules")
        .and_then(Value::as_array)
        .map(|rules| {
            rules
                .iter()
                .filter(|rule| {
                    let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
                    if !id.starts_with(prefix) {
                        return false;
                    }
                    rule.get("deadline")
                        .and_then(Value::as_str)
                        .is_none_or(|deadline| deadline.is_empty() || deadline <= day)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default())
}

fn schedule_lines(runtime: SetupRuntime, day: &str) -> CoreResult<Vec<Value>> {
    let schedule = runtime_schedule(
        &Value::String(runtime_schedule_key(runtime).to_owned()),
        day,
    )?;
    Ok(schedule
        .get("lines")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

fn vers_contains(rule: &Value, value: &str) -> bool {
    rule.get("vers")
        .and_then(Value::as_str)
        .is_some_and(|vers| vers_contains_str(vers, value).unwrap_or(false))
}

fn status(runtime: SetupRuntime, rules: &[Value], value: &str) -> VersionStatus {
    if runtime == SetupRuntime::Python {
        let Some(line) = PYTHON_VERSION
            .captures(value)
            .and_then(|captured| captured.get(1))
            .map(|m| m.as_str().to_owned())
        else {
            return VersionStatus {
                line: None,
                ended: false,
            };
        };
        let ended = rules.iter().any(|rule| vers_contains(rule, value));
        return VersionStatus {
            line: Some(line),
            ended,
        };
    }
    match classify_node_version(value) {
        NodeVersionClass::Versions { lowest, highest } => VersionStatus {
            line: Some(lowest.split('.').next().unwrap_or("").to_owned()),
            ended: rules
                .iter()
                .any(|rule| vers_contains(rule, &lowest) && vers_contains(rule, &highest)),
        },
        NodeVersionClass::Unclassified { .. } => VersionStatus {
            line: None,
            ended: false,
        },
    }
}

fn findings_at(
    nodes: &[yaml::Node],
    findings: &[Finding],
    lines: &LineCounter,
    state: &impl Fn(&str) -> VersionStatus,
) -> Vec<Finding> {
    let mut affected: HashSet<usize> = HashSet::new();
    for node in nodes {
        if !node.is_scalar() {
            continue;
        }
        let Some(text) = node.runtime_input_text() else {
            continue;
        };
        if !state(&text).ended {
            continue;
        }
        affected.insert(lines.line_pos(node.range.0).0);
    }
    findings
        .iter()
        .filter(|finding| {
            finding
                .location
                .line
                .is_some_and(|line| affected.contains(&(line as usize)))
        })
        .cloned()
        .collect()
}

fn literal_node(node: &Node) -> bool {
    node.is_scalar()
        && node.anchor.is_none()
        && node.tag.is_none()
        && node.scalar().is_some_and(|scalar| {
            matches!(
                scalar.scalar_type,
                yaml::ScalarType::Plain
                    | yaml::ScalarType::QuoteSingle
                    | yaml::ScalarType::QuoteDouble
            )
        })
}

fn supported(lines: &[Value], version: Option<&str>, day: &str) -> bool {
    let Some(version) = version else {
        return false;
    };
    lines
        .iter()
        .find(|line| line.get("line").and_then(Value::as_str) == Some(version))
        .is_some_and(|line| line_supported(line, day).unwrap_or(false))
}

fn matrix_edit(
    contents: &str,
    list: &Node,
    day: &str,
    state: &impl Fn(&str) -> VersionStatus,
    restrictions: bool,
    lines: &[Value],
) -> Result<Edit, String> {
    if restrictions {
        return Err(
            "The runtime matrix has include or exclude entries that require manual review."
                .to_owned(),
        );
    }
    let items = list.seq_items().unwrap_or(&[]);
    if !list.flow || list.anchor.is_some() || list.tag.is_some() || !items.iter().all(literal_node)
    {
        return Err("The runtime matrix is not a single-line literal list.".to_owned());
    }
    let (start, end) = list.range;
    if slice_utf16(contents, start, end).contains('\n') {
        return Err("The runtime matrix is not a single-line literal list.".to_owned());
    }
    let survivors: Vec<&Node> = items
        .iter()
        .filter(|node| {
            let text = node.runtime_input_text().unwrap_or_default();
            !state(&text).ended
        })
        .collect();
    let has_supported = survivors.iter().any(|node| {
        let text = node.runtime_input_text().unwrap_or_default();
        let line = state(&text).line;
        supported(lines, line.as_deref(), day)
    });
    if !has_supported {
        return Err(
            "Removing end-of-life entries would leave no known supported runtime in the matrix."
                .to_owned(),
        );
    }
    let replacement = format!(
        "[{}]",
        survivors
            .iter()
            .map(|node| slice_utf16(contents, node.range.0, node.range.1))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(Edit::new(start, end, replacement))
}

fn scalar_edit(
    contents: &str,
    runtime: SetupRuntime,
    node: &Node,
    target: &mut dyn RuntimeTarget,
) -> CoreResult<Result<Edit, String>> {
    if !literal_node(node) {
        return Ok(Err(
            "The workflow input is not a single literal runtime version.".to_owned(),
        ));
    }
    let current = node.runtime_input_text().unwrap_or_default();
    let next = target.target(runtime, &current)?;
    let Some(next) = next.filter(|next| !next.is_empty() && *next != current) else {
        return Ok(Err(target.held(runtime).unwrap_or_else(|| {
            "No higher supported runtime line is known.".to_owned()
        })));
    };
    let (start, end) = node.range;
    let raw = slice_utf16(contents, start, end);
    let updated = if current.starts_with('v') {
        format!("v{next}")
    } else {
        next
    };
    let replacement = raw.replacen(&current, &updated, 1);
    if replacement == raw || raw.contains('\n') {
        return Ok(Err(
            "The workflow input uses an escape or multiline syntax.".to_owned(),
        ));
    }
    Ok(Ok(Edit::new(start, end, replacement)))
}

#[allow(clippy::too_many_arguments)]
fn plan_runtime(
    contents: &str,
    runtime: SetupRuntime,
    findings: &[Finding],
    day: &str,
    rules: &[Value],
    target: &mut dyn RuntimeTarget,
    refuse: &mut dyn FnMut(&Finding, &str),
    schedule_lines: &[Value],
) -> CoreResult<Vec<Edit>> {
    let SetupRuntimeInputs {
        lines,
        inputs,
        anchored,
    } = setup_runtime_inputs(contents, runtime);
    if anchored {
        for finding in findings {
            refuse(finding, "The workflow uses YAML anchors or aliases.");
        }
        return Ok(Vec::new());
    }
    let state = |value: &str| status(runtime, rules, value);
    let mut edits: IndexMap<usize, Edit> = IndexMap::new();
    let mut used: HashSet<String> = HashSet::new();
    for input in inputs {
        let nodes: Vec<Node> = match &input.list {
            Some(list) => list.seq_items().unwrap_or(&[]).to_vec(),
            None => vec![input.version.clone()],
        };
        let matching = findings_at(&nodes, findings, &lines, &state);
        if matching.is_empty() {
            continue;
        }
        for item in &matching {
            used.insert(item.id.clone());
        }
        let edit = match &input.list {
            Some(list) => matrix_edit(
                contents,
                list,
                day,
                &state,
                input.restrictions,
                schedule_lines,
            ),
            None => scalar_edit(contents, runtime, &input.version, target)?,
        };
        match edit {
            Err(reason) => {
                for item in &matching {
                    refuse(item, &reason);
                }
            }
            Ok(edit) => {
                edits.insert(edit.start, edit);
            }
        }
    }
    for item in findings {
        if !used.contains(&item.id) {
            refuse(
                item,
                "The runtime is not a literal end-of-life version at the finding.",
            );
        }
    }
    Ok(edits.into_values().collect())
}

pub struct SetupRuntimePlanner {
    day: String,
}

pub fn setup_runtime_planner(result: &ScanResult) -> SetupRuntimePlanner {
    let day = match &result.as_of {
        Some(day) => day.clone(),
        None => slice_utf16(&result.scanned_at, 0, 10),
    };
    SetupRuntimePlanner { day }
}

impl SetupRuntimePlanner {
    pub fn plan(
        &self,
        contents: &str,
        findings: &[Finding],
        refuse: &mut dyn FnMut(&Finding, &str),
        target: &mut dyn RuntimeTarget,
    ) -> CoreResult<Vec<Edit>> {
        let mut edits = Vec::new();
        for runtime in [SetupRuntime::Node, SetupRuntime::Python] {
            let prefix = rule_prefix(runtime);
            let selected: Vec<Finding> = findings
                .iter()
                .filter(|finding| finding.rule_id.starts_with(prefix))
                .cloned()
                .collect();
            if selected.is_empty() {
                continue;
            }
            let rules = rules_for(runtime, &self.day)?;
            let lines = schedule_lines(runtime, &self.day)?;
            edits.extend(plan_runtime(
                contents, runtime, &selected, &self.day, &rules, target, refuse, &lines,
            )?);
        }
        Ok(edits)
    }
}

pub fn setup_runtime_plan(
    result: &ScanResult,
    contents: &str,
    findings: &[Finding],
    refuse: &mut dyn FnMut(&Finding, &str),
    target: &mut dyn RuntimeTarget,
) -> CoreResult<Vec<Edit>> {
    setup_runtime_planner(result).plan(contents, findings, refuse, target)
}
