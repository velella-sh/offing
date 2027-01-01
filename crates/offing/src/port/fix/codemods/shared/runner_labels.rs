//! Port of `src/fix/codemods/shared/runner-labels.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::detectors::github_actions_matrix::{
    expand_matrix, job_entries, parse_document as parse_matrix_document, to_js,
};
use crate::port::detectors::github_actions_runners::runner_rule_index;
use crate::port::detectors::special_support::js_space_pattern;
use crate::port::ebb_data::load_data_file;
use crate::port::fix::codemods::shared::edits::{Edit, apply_edits, slice_utf16};
use crate::port::fix::codemods::shared::yaml::{
    self, Document, LineCounter, Node, ScalarType, ScalarValue,
};
use crate::port::required::{CoreResult, js_trim};
use crate::types::Finding;

static LABEL_REPLACEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^((?:ubuntu|windows|macos)-[a-z0-9.-]*[a-z0-9])(?: or later)?$").unwrap()
});
static MATRIX_EXPRESSION: LazyLock<Regex> = LazyLock::new(|| {
    let space = js_space_pattern(r"\s");
    Regex::new(&r"^\$\{\{SPACE*matrix\.([A-Za-z0-9_-]+)SPACE*\}\}$".replace("SPACE", &space))
        .unwrap()
});
static BARE_REMOVAL: LazyLock<Regex> = LazyLock::new(|| {
    let space = js_space_pattern(r"\s");
    Regex::new(&r"^SPACE*-SPACE+$".replace("SPACE", &space)).unwrap()
});

fn literal(node: &Node) -> bool {
    node.scalar().is_some_and(|scalar| {
        matches!(scalar.value, ScalarValue::String(_))
            && node.tag.is_none()
            && matches!(
                scalar.scalar_type,
                ScalarType::Plain | ScalarType::QuoteSingle | ScalarType::QuoteDouble
            )
    })
}

fn scalar_string(node: &Node) -> String {
    node.scalar_string().unwrap_or("").to_owned()
}

#[derive(Clone)]
struct Source {
    job: Node,
    job_start: usize,
    labels: Vec<Node>,
    list: Option<Node>,
    rules: Vec<Node>,
    matrix: bool,
}

fn matrix_source(job: &Node, key: &str, job_start: usize) -> Option<Source> {
    let strategy = job.map_get("strategy")?;
    if !strategy.is_map() {
        return None;
    }
    let matrix = strategy.map_get("matrix")?;
    if !matrix.is_map() {
        return None;
    }
    let vector = matrix.map_get(key);
    let list = vector.filter(|node| node.is_seq()).cloned();
    let mut rules = Vec::new();
    for name in ["include", "exclude"] {
        if let Some(entries) = matrix.map_get(name).filter(|node| node.is_seq()) {
            for entry in entries.seq_items().unwrap_or(&[]) {
                if entry.is_map()
                    && let Some(value) = entry.map_get(key)
                    && literal(value)
                {
                    rules.push(value.clone());
                }
            }
        }
    }
    let labels = list
        .as_ref()
        .map(|list| {
            list.seq_items()
                .unwrap_or(&[])
                .iter()
                .filter(|node| literal(node))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    Some(Source {
        job: job.clone(),
        job_start,
        labels,
        list,
        rules,
        matrix: true,
    })
}

fn follow(document: &Document, node: Node) -> Node {
    let mut current = node;
    let mut depth = 0usize;
    while let yaml::NodeKind::Alias(name) = &current.kind {
        if depth > 100 {
            break;
        }
        let Some(next) = document.anchors.get(name) else {
            break;
        };
        current = next.clone();
        depth += 1;
    }
    current
}

fn label_nodes(value: Option<&Node>, document: &Document) -> Vec<Node> {
    let Some(node) = value.cloned() else {
        return Vec::new();
    };
    let node = follow(document, node);
    if node.is_map() {
        return label_nodes(node.map_get("labels"), document);
    }
    if let Some(items) = node.seq_items() {
        return items
            .iter()
            .cloned()
            .map(|item| follow(document, item))
            .collect();
    }
    vec![node]
}

fn sources_of(document: &Document) -> Vec<Source> {
    let Some(root) = document.contents.as_ref() else {
        return Vec::new();
    };
    let Some(jobs) = root.map_get("jobs").filter(|node| node.is_map()) else {
        return Vec::new();
    };
    let mut sources = Vec::new();
    for pair in jobs.map_entries().unwrap_or(&[]) {
        let job = &pair.value;
        if !job.is_map() {
            continue;
        }
        let job_start = job.range.0;
        let nodes: Vec<Node> = label_nodes(job.map_get("runs-on"), document)
            .into_iter()
            .filter(literal)
            .collect();
        if nodes
            .iter()
            .any(|node| scalar_string(node).to_lowercase() == "self-hosted")
        {
            continue;
        }
        let keys: Vec<String> = nodes
            .iter()
            .filter_map(|node| {
                MATRIX_EXPRESSION
                    .captures(js_trim(&scalar_string(node)))
                    .and_then(|captured| captured.get(1))
                    .map(|m| m.as_str().to_owned())
            })
            .collect();
        sources.push(Source {
            job: job.clone(),
            job_start,
            labels: nodes,
            list: None,
            rules: Vec::new(),
            matrix: false,
        });
        for key in keys {
            if let Some(source) = matrix_source(job, &key, job_start) {
                sources.push(source);
            }
        }
    }
    sources
}

fn duplicates(contents: &str, job_index: Option<usize>) -> usize {
    let Some(index) = job_index else {
        return 0;
    };
    let Some(document) = parse_matrix_document(contents) else {
        return 0;
    };
    if !document.contents.is_map() {
        return 0;
    }
    let Some(jobs) =
        crate::port::detectors::github_actions_matrix::map_get(&document.contents, "jobs")
    else {
        return 0;
    };
    let Some(node) = jobs
        .map_entries()
        .and_then(|entries| entries.get(index))
        .map(|entry| entry.value.clone())
    else {
        return 0;
    };
    if !node.is_map() {
        return 0;
    }
    let Some(matrix) = expand_matrix(&document, &node) else {
        return 0;
    };
    let mut keys = Vec::new();
    for combination in &matrix.combinations {
        let mut pairs: Vec<(String, Value)> = combination
            .iter()
            .map(|(key, node)| (key.clone(), to_js(&document, node)))
            .collect();
        pairs.sort_by(|left, right| locale_compare(&left.0, &right.0));
        let json: Value = Value::Array(
            pairs
                .into_iter()
                .map(|(key, value)| Value::Array(vec![Value::String(key), value]))
                .collect(),
        );
        keys.push(serde_json::to_string(&json).unwrap_or_default());
    }
    let unique: HashSet<&String> = keys.iter().collect();
    keys.len().saturating_sub(unique.len())
}

fn named_elsewhere(job: &Node, label: &str, edited: &HashSet<usize>) -> bool {
    let escaped = label.replace('.', "\\.");
    let Ok(pattern) = FancyRegex::new(&format!(
        r#"(?i)(?<![A-Za-z0-9_.-]){escaped}(?![A-Za-z0-9_.-])"#
    )) else {
        return false;
    };
    let mut scalars = Vec::new();
    job.visit_scalars(&mut scalars);
    scalars.into_iter().any(|node| {
        if edited.contains(&node.range.0) {
            return false;
        }
        node.scalar_string()
            .is_some_and(|value| pattern.is_match(value).unwrap_or(false))
    })
}

fn rewrite(contents: &str, node: &Node, next: &str) -> Option<Edit> {
    let value = scalar_string(node);
    let (start, end) = node.range;
    let raw = slice_utf16(contents, start, end);
    let replacement = raw.replacen(&value, next, 1);
    (replacement != raw && !raw.contains('\n')).then(|| Edit::new(start, end, replacement))
}

fn last_newline_before(contents: &str, offset: usize) -> usize {
    let units: Vec<u16> = contents.encode_utf16().collect();
    let limit = offset.min(units.len());
    let mut index = limit;
    while index > 0 {
        index -= 1;
        if units[index] == b'\n' as u16 {
            return index + 1;
        }
    }
    0
}

fn first_newline_from(contents: &str, offset: usize) -> Option<usize> {
    let units: Vec<u16> = contents.encode_utf16().collect();
    let start = offset.min(units.len());
    units[start..]
        .iter()
        .position(|unit| *unit == b'\n' as u16)
        .map(|index| start + index + 1)
}

fn removal(contents: &str, list: &Node, node: &Node) -> Option<Edit> {
    let items = list.seq_items().unwrap_or(&[]);
    let index = items.iter().position(|item| item == node)?;
    let (start, end) = node.range;
    if list.flow {
        let previous = index.checked_sub(1).and_then(|i| items.get(i));
        let following = items.get(index + 1);
        let span = if let Some(previous) = previous.filter(|node| literal(node)) {
            Some((previous.range.1, end))
        } else {
            following
                .filter(|node| literal(node))
                .map(|following| (start, following.range.0))
        }?;
        return (!slice_utf16(contents, span.0, span.1).contains('\n'))
            .then(|| Edit::new(span.0, span.1, ""));
    }
    let from = last_newline_before(contents, start);
    let to = first_newline_from(contents, end).unwrap_or(0);
    let bare = BARE_REMOVAL.is_match(&slice_utf16(contents, from, start))
        && js_trim(&slice_utf16(contents, end, to)).is_empty();
    bare.then(|| Edit::new(from, to, ""))
}

fn same(value: &str, other: &str) -> bool {
    js_trim(value).to_lowercase() == other.to_lowercase()
}

fn edits_for(
    contents: &str,
    source: &Source,
    label: &str,
    next: &str,
) -> Result<Vec<Edit>, String> {
    let old: Vec<Node> = source
        .labels
        .iter()
        .filter(|node| same(&scalar_string(node), label))
        .cloned()
        .collect();
    let rules: Vec<Node> = source
        .rules
        .iter()
        .filter(|node| same(&scalar_string(node), label))
        .cloned()
        .collect();
    let nodes: Vec<Node> = old.iter().chain(rules.iter()).cloned().collect();
    if nodes.iter().any(|node| node.anchor.is_some()) {
        return Err("The runner label carries a YAML anchor.".to_owned());
    }
    let edited: HashSet<usize> = nodes.iter().map(|node| node.range.0).collect();
    if source.matrix && named_elsewhere(&source.job, label, &edited) {
        return Err(format!(
            "The job names {label} outside the matrix values, so rewriting them could change what it does."
        ));
    }
    let present = source
        .labels
        .iter()
        .any(|node| same(&scalar_string(node), next));
    let dropped: Vec<Node> = match &source.list {
        Some(_) => {
            if present {
                old.clone()
            } else {
                old.iter().skip(1).cloned().collect()
            }
        }
        None => Vec::new(),
    };
    if !dropped.is_empty()
        && source
            .rules
            .iter()
            .any(|node| same(&scalar_string(node), label) || same(&scalar_string(node), next))
    {
        return Err(format!(
            "{next} would repeat a matrix combination, and `include` or `exclude` depends on these values."
        ));
    }
    if !source.matrix && present {
        return Err(format!("`runs-on` already lists {next}."));
    }
    let mut edits = Vec::new();
    for node in &nodes {
        let edit = if dropped
            .iter()
            .any(|dropped| dropped.range.0 == node.range.0)
        {
            source
                .list
                .as_ref()
                .and_then(|list| removal(contents, list, node))
        } else {
            rewrite(contents, node, next)
        };
        let Some(edit) = edit else {
            return Err(
                "The runner label is written in a form Offing cannot edit without changing the formatting."
                    .to_owned(),
            );
        };
        edits.push(edit);
    }
    Ok(edits)
}

fn rules_by_label() -> CoreResult<IndexMap<String, Value>> {
    let document = load_data_file("registry/github-actions.json")?;
    let rules: Vec<Value> = document
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(runner_rule_index(&rules))
}

struct JobPlan {
    edits: IndexMap<usize, Edit>,
    findings: Vec<Finding>,
}

#[allow(clippy::too_many_arguments)]
fn plan_finding(
    contents: &str,
    lines: &LineCounter,
    sources: &[Source],
    rules: &IndexMap<String, Value>,
    finding: &Finding,
    planned: &mut IndexMap<usize, JobPlan>,
) -> Option<String> {
    let next = LABEL_REPLACEMENT
        .captures(finding.replacement.as_deref().unwrap_or(""))
        .and_then(|captured| captured.get(1))
        .map(|m| m.as_str().to_owned());
    let mut reason: Option<String> = Some(
        "The line does not write the runner label as a literal value that Offing can rewrite."
            .to_owned(),
    );
    for source in sources {
        let node = source
            .labels
            .iter()
            .chain(source.rules.iter())
            .find(|item| {
                let line_matches = finding
                    .location
                    .line
                    .is_some_and(|line| lines.line_pos(item.range.0).0 as f64 == line);
                if !line_matches {
                    return false;
                }
                let value = scalar_string(item);
                let rule = rules.get(&js_trim(&value).to_lowercase());
                rule.and_then(|rule| rule.get("id")).and_then(Value::as_str)
                    == Some(finding.rule_id.as_str())
            });
        let Some(node) = node else {
            continue;
        };
        let edits = match &next {
            Some(next) => edits_for(contents, source, js_trim(&scalar_string(node)), next),
            None => Err("The rule names no replacement runner label.".to_owned()),
        };
        let edits = match edits {
            Ok(edits) => edits,
            Err(reason) => return Some(reason),
        };
        let plan = planned.entry(source.job_start).or_insert_with(|| JobPlan {
            edits: IndexMap::new(),
            findings: Vec::new(),
        });
        for edit in edits {
            plan.edits.insert(edit.start, edit);
        }
        if !plan.findings.iter().any(|item| item.id == finding.id) {
            plan.findings.push(finding.clone());
        }
        reason = None;
    }
    reason
}

fn distinct_edits(
    contents: &str,
    document: &Document,
    planned: &IndexMap<usize, JobPlan>,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Vec<Edit> {
    let jobs = document
        .contents
        .as_ref()
        .and_then(|root| root.map_get("jobs"))
        .filter(|node| node.is_map());
    let mut all: IndexMap<usize, Edit> = IndexMap::new();
    for (job_start, plan) in planned {
        let index = jobs.and_then(|jobs| {
            jobs.map_entries()
                .unwrap_or(&[])
                .iter()
                .position(|pair| pair.value.range.0 == *job_start)
        });
        let edits: Vec<Edit> = plan.edits.values().cloned().collect();
        let updated = apply_edits(contents, &edits);
        if duplicates(&updated, index) > duplicates(contents, index) {
            for finding in &plan.findings {
                refuse(finding, "The new label would repeat a matrix combination.");
            }
            continue;
        }
        for edit in edits {
            all.insert(edit.start, edit);
        }
    }
    all.into_values().collect()
}

/// Rewrites the runner labels a finding names, written directly or through its matrix values.
pub fn plan_runner_labels(
    contents: &str,
    findings: &[Finding],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Vec<Edit>> {
    if findings.is_empty() {
        return Ok(Vec::new());
    }
    let lines = LineCounter::new(contents);
    let document = yaml::parse_document(contents);
    if document.has_aliases() {
        for finding in findings {
            refuse(finding, "The workflow uses YAML aliases.");
        }
        return Ok(Vec::new());
    }
    let sources = sources_of(&document);
    let rules = rules_by_label()?;
    let mut planned: IndexMap<usize, JobPlan> = IndexMap::new();
    for finding in findings {
        if let Some(reason) =
            plan_finding(contents, &lines, &sources, &rules, finding, &mut planned)
        {
            refuse(finding, &reason);
        }
    }
    Ok(distinct_edits(contents, &document, &planned, refuse))
}

#[allow(dead_code)]
fn job_entry_count(contents: &str) -> usize {
    parse_matrix_document(contents)
        .map(|document| job_entries(&document.contents).len())
        .unwrap_or(0)
}
