//! Port of `src/detectors/github-actions-runtime.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

use crate::port::detectors::github_actions_matrix::{map_get, matrix_note, parse_document};
use crate::port::detectors::github_actions_node::{SetupRuntime, setup_runtime_versions};
use crate::port::forecast_version::with_forecast_version;
use crate::port::required::{CoreResult, JsError};
use crate::port::rule_finding::rule_finding;
use crate::port::verdict::rule_covers;
use crate::types::{
    DetectorFinding, DetectorUnclassifiedReference, EvidenceSource, MigrationGuidance,
    SourceLocation,
};

pub const ACTION_RUNTIME_TARGET: &str = "node24";

fn notice_source(rule: Option<&Value>) -> Option<Value> {
    let sources = rule?.get("sources")?.as_array()?;
    sources
        .iter()
        .find(|source| {
            source
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|url| url.contains("github.blog/changelog/"))
        })
        .or_else(|| sources.first())
        .cloned()
}

pub struct ActionRuntime {
    pub node: String,
    pub line: usize,
}

/// Reads `runs.using` of an action metadata file when it names node12 or node16.
pub fn action_runtime(contents: &str) -> Option<ActionRuntime> {
    let document = parse_document(contents)?;
    if !document.contents.is_map() {
        return None;
    }
    let runs = map_get(&document.contents, "runs")?;
    if !runs.is_map() {
        return None;
    }
    let main = map_get(runs, "main")?;
    match &main.kind {
        crate::port::detectors::github_actions_matrix::NodeKind::Scalar(scalar) => {
            match &scalar.value {
                crate::port::detectors::github_actions_matrix::ScalarValue::String(_) => {}
                _ => return None,
            }
        }
        _ => return None,
    }
    let node = map_get(runs, "using")?;
    let scalar = node.scalar()?;
    let value = match &scalar.value {
        crate::port::detectors::github_actions_matrix::ScalarValue::String(text)
            if text == "node12" || text == "node16" =>
        {
            text.clone()
        }
        _ => return None,
    };
    Some(ActionRuntime {
        node: value,
        line: node.line,
    })
}

fn rule_string<'a>(rule: &'a Value, key: &str) -> Option<&'a str> {
    rule.get(key).and_then(Value::as_str)
}

/// Keep the Node.js rule identity while citing GitHub's separate runner deadlines and replacement.
pub fn action_runtime_finding(
    contents: &str,
    path: &str,
    node_legacy: Option<&Value>,
    action_rules: &[Value],
) -> CoreResult<Option<DetectorFinding>> {
    let Some(node_legacy) = node_legacy else {
        return Ok(None);
    };
    let Some(runtime) = action_runtime(contents) else {
        return Ok(None);
    };
    let old = &runtime.node;
    let runtime_rule = action_rules
        .iter()
        .find(|rule| rule_string(rule, "id").is_some_and(|id| id.ends_with(&format!(".{old}"))));
    let target_rule = action_rules
        .iter()
        .find(|rule| rule_string(rule, "id").is_some_and(|id| id.ends_with(".node20")));
    let mut sources: Vec<Value> = Vec::new();
    for rule in [runtime_rule, target_rule] {
        if let Some(source) = notice_source(rule) {
            let url = source.get("url").cloned();
            if !sources
                .iter()
                .any(|existing| existing.get("url") == url.as_ref())
            {
                sources.push(source);
            }
        }
    }
    let summary = format!("{path} declares the retired GitHub Actions JavaScript runtime {old}.");
    let mut finding = rule_finding(node_legacy, path, runtime.line as f64, &summary)?;
    finding.title = format!("GitHub Actions JavaScript runtime {old} is retired");
    if let Some(deadline) = runtime_rule.and_then(|rule| rule_string(rule, "deadline")) {
        finding.deadline = Some(deadline.to_owned());
    }
    finding.replacement = Some(ACTION_RUNTIME_TARGET.to_owned());
    finding.sources = sources
        .into_iter()
        .map(serde_json::from_value::<EvidenceSource>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| JsError::type_error(error.to_string()))?;
    let migration = json!({
        "constraints": ["Node.js 24 needs a supported GitHub Actions runner."],
        "steps": [{
            "id": "runtime",
            "title": "Update the JavaScript action",
            "instructions": "Set runs.using to node24 and test the action on a supported runner.",
            "targets": "declaration",
        }],
        "verification": [],
    });
    finding.migration = Some(
        serde_json::from_value::<MigrationGuidance>(migration)
            .map_err(|error| JsError::type_error(error.to_string()))?,
    );
    Ok(Some(finding))
}

static PYTHON_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+\.\d+(?:\.\d+)?$").unwrap());

/// Return the first applicable runtime rule for one installed Python release.
pub fn installed_python_rule(rules: &[Value], version: &str) -> Option<Value> {
    rules
        .iter()
        .find(|rule| rule_covers(rule, version).unwrap_or(false))
        .cloned()
}

pub fn judge_setup_python(
    contents: &str,
    path: &str,
    rules: &[Value],
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    let mut seen = HashSet::new();
    for entry in setup_runtime_versions(contents, SetupRuntime::Python) {
        if !PYTHON_VERSION.is_match(&entry.value) {
            if entry.expression {
                unclassified.push(DetectorUnclassifiedReference {
                    component: "actions/setup-python".to_owned(),
                    reference: format!("python-version: {}", entry.value),
                    reason: format!(
                        "the version is an expression, which Offing does not evaluate{}",
                        matrix_note(entry.combinations.as_deref())
                    ),
                    location: SourceLocation {
                        path: path.to_owned(),
                        line: Some(entry.line as f64),
                        column: None,
                        json_pointer: None,
                    },
                });
            }
            continue;
        }
        let Some(rule) = installed_python_rule(rules, &entry.value) else {
            continue;
        };
        let summary = format!(
            "{path} installs Python {} with actions/setup-python{}. {}",
            entry.value,
            matrix_note(entry.combinations.as_deref()),
            rule_string(&rule, "summary").unwrap_or("")
        );
        let finding = rule_finding(&rule, path, entry.line as f64, &summary)?;
        if seen.insert(finding.id.clone()) {
            let value = serde_json::to_value(&finding)
                .map_err(|error| JsError::error(error.to_string()))?;
            with_forecast_version(&value, Some(&entry.value))?;
            findings.push(finding);
        }
    }
    Ok(())
}
