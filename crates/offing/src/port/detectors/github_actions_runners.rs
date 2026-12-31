//! Port of `src/detectors/github-actions-runners.ts`.

use std::collections::HashSet;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::github_actions_matrix::{
    InputScope, Node, NodeKind, Scalar, ScalarValue, expand_matrix, follow, map_get, matrix_note,
    parse_document, resolve_input,
};
use crate::port::required::{CoreResult, JsError, js_string};
use crate::types::{
    DetectorFinding, DetectorUnclassifiedReference, EvidenceSource, MigrationGuidance, Severity,
    SourceLocation,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnerLabel {
    pub value: String,
    pub line: usize,
    pub expression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combinations: Option<Vec<String>>,
}

/// The label nodes of one `runs-on` value: a string, a list, or the `labels` of a `group` mapping.
pub fn label_nodes(
    value: Option<&Node>,
    document: &crate::port::detectors::github_actions_matrix::Document,
) -> Vec<Node> {
    let Some(node) = follow(document, value) else {
        return Vec::new();
    };
    if node.is_map() {
        return label_nodes(map_get(&node, "labels"), document);
    }
    if node.is_seq() {
        return node
            .seq_items()
            .unwrap_or(&[])
            .iter()
            .filter_map(|item| follow(document, Some(item)))
            .collect();
    }
    vec![node]
}

/// Every GitHub-hosted runner label of every job, with the line it is written on.
///
/// `declared` holds lower-case labels of the repository's own runners; `self-hosted` is always own.
pub fn runner_labels(contents: &str, declared: Option<&HashSet<String>>) -> Vec<RunnerLabel> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let Some(jobs) = map_get(&document.contents, "jobs") else {
        return Vec::new();
    };
    if !jobs.is_map() {
        return Vec::new();
    }
    let workflow_env = map_get(&document.contents, "env").cloned();
    let is_own = |value: &str| {
        let lower = value.to_lowercase();
        lower == "self-hosted" || declared.is_some_and(|set| set.contains(&lower))
    };
    let mut result = Vec::new();
    for entry in jobs.map_entries().unwrap_or(&[]) {
        let job = &entry.value;
        if !job.is_map() {
            continue;
        }
        let scope = InputScope {
            document: &document,
            matrix: expand_matrix(&document, job),
            env: vec![map_get(job, "env").cloned(), workflow_env.clone()],
        };
        let labels: Vec<Vec<crate::port::detectors::github_actions_matrix::ResolvedInput>> =
            label_nodes(map_get(job, "runs-on"), &document)
                .iter()
                .map(|node| {
                    let is_string = matches!(
                        &node.kind,
                        NodeKind::Scalar(Scalar {
                            value: ScalarValue::String(_),
                            ..
                        })
                    );
                    if is_string {
                        resolve_input(&scope, node)
                    } else {
                        Vec::new()
                    }
                })
                .collect();
        if labels
            .iter()
            .any(|values| !values.is_empty() && values.iter().all(|label| is_own(&label.value)))
        {
            continue;
        }
        for values in labels {
            for label in values {
                if !is_own(&label.value) {
                    result.push(RunnerLabel {
                        value: label.value,
                        line: label.line,
                        expression: label.expression,
                        combinations: label.combinations,
                    });
                }
            }
        }
    }
    result
}

pub type RunnerRuleIndex = IndexMap<String, Value>;

/// The runner rules of the `github-actions` registry, keyed by each label they name.
pub fn runner_rule_index(rules: &[Value]) -> RunnerRuleIndex {
    let mut index = IndexMap::new();
    for rule in rules {
        let Some(id) = rule.get("id").and_then(Value::as_str) else {
            continue;
        };
        if !id.starts_with("github-actions.runner.") {
            continue;
        }
        let labels = rule.get("x-github-runners").and_then(|hint| {
            if hint.is_object() {
                hint.get("labels")
            } else {
                None
            }
        });
        let Some(Value::Array(labels)) = labels else {
            continue;
        };
        for label in labels {
            index.insert(js_string(Some(label)).to_lowercase(), rule.clone());
        }
    }
    index
}

fn from_value<T: serde::de::DeserializeOwned>(value: Option<&Value>, field: &str) -> CoreResult<T> {
    let value = value.ok_or_else(|| JsError::type_error(format!("missing rule.{field}")))?;
    serde_json::from_value(value.clone()).map_err(|error| JsError::type_error(error.to_string()))
}

fn finding_from_rule(
    rule: &Value,
    path: &str,
    line: usize,
    summary: String,
) -> CoreResult<DetectorFinding> {
    let rule_id = rule
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| JsError::type_error("missing rule.id"))?
        .to_owned();
    let title = rule
        .get("title")
        .and_then(Value::as_str)
        .ok_or_else(|| JsError::type_error("missing rule.title"))?
        .to_owned();
    let severity: Severity = from_value(rule.get("severity"), "severity")?;
    let sources: Vec<EvidenceSource> = from_value(rule.get("sources"), "sources")?;
    let migration: Option<MigrationGuidance> = rule
        .get("migration")
        .filter(|value| !value.is_null())
        .map(|value| {
            serde_json::from_value(value.clone())
                .map_err(|error| JsError::type_error(error.to_string()))
        })
        .transpose()?;
    Ok(DetectorFinding {
        id: format!("{rule_id}:{path}:{line}"),
        rule_id,
        title,
        summary,
        severity,
        confidence: None,
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(line as f64),
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: rule
            .get("replacement")
            .and_then(Value::as_str)
            .map(str::to_owned),
        requires: None,
        deadline: rule
            .get("deadline")
            .and_then(Value::as_str)
            .map(str::to_owned),
        support: None,
        sources,
        advisory_ids: None,
        usages: None,
        impact: None,
        migration,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

/// Judges each job's `runs-on` labels with the runner rules, appending to `findings` and `unclassified`.
pub fn judge_runners(
    contents: &str,
    path: &str,
    rules: &RunnerRuleIndex,
    findings: &mut Vec<DetectorFinding>,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<()> {
    let mut seen = HashSet::new();
    for RunnerLabel {
        value,
        line,
        expression,
        combinations,
    } in runner_labels(contents, None)
    {
        if !seen.insert(format!("{line}:{value}")) {
            continue;
        }
        let rule = rules.get(&value.to_lowercase());
        if expression {
            unclassified.push(DetectorUnclassifiedReference {
                component: "runs-on".to_owned(),
                reference: value,
                reason: "the runner label is an expression, which Offing does not evaluate"
                    .to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(line as f64),
                    column: None,
                    json_pointer: None,
                },
            });
        } else if let Some(rule) = rule {
            let summary = format!(
                "{path} runs a job on {value}{}. {}",
                matrix_note(combinations.as_deref()),
                rule.get("summary").and_then(Value::as_str).unwrap_or("")
            );
            findings.push(finding_from_rule(rule, path, line, summary)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const POSITIVE: &str = include_str!(
        "../../../../../tests/fixtures/github-actions/runner-labels/positive/.github/workflows/runner-labels.yml"
    );
    const NEGATIVE: &str = include_str!(
        "../../../../../tests/fixtures/github-actions/runner-labels/negative/.github/workflows/runner-labels.yml"
    );

    #[test]
    fn reads_string_list_and_group_runner_labels_with_lines() {
        let labels = runner_labels(POSITIVE, None);
        assert_eq!(
            labels
                .iter()
                .map(|label| (label.value.as_str(), label.line))
                .collect::<Vec<_>>(),
            [
                ("ubuntu-20.04", 5),
                ("macos-12", 9),
                ("Windows-2019", 14),
                ("ubuntu-22.04", 20),
                ("macos-13", 24),
            ]
        );
    }

    #[test]
    fn skips_self_hosted_jobs_and_marks_dynamic_labels() {
        let labels = runner_labels(NEGATIVE, None);
        assert_eq!(
            labels
                .iter()
                .map(|label| (label.value.as_str(), label.line, label.expression))
                .collect::<Vec<_>>(),
            [("ubuntu-latest", 6, false), ("${{ matrix.os }}", 14, true)]
        );
        let lower = HashSet::from(["ubuntu-20.04".to_owned()]);
        let own = runner_labels("[self-hosted]", Some(&lower));
        assert!(own.is_empty());
        let one = "jobs:\n  own:\n    runs-on: [ubuntu-20.04]\n";
        let labels = runner_labels(one, Some(&lower));
        assert!(labels.is_empty());
    }

    #[test]
    fn indexes_runner_rules_by_lower_case_label_and_judges_findings() {
        let rules = vec![
            serde_json::json!({
                "id": "github-actions.runner.ubuntu-20-04",
                "title": "ubuntu-20.04 is retired",
                "summary": "Retirement date 2025-04-15.",
                "severity": "high",
                "deadline": "2025-04-15",
                "replacement": "ubuntu-latest",
                "sources": [{"title": "Runner", "url": "https://example.test/runner"}],
                "x-github-runners": {"labels": ["ubuntu-20.04"]}
            }),
            serde_json::json!({
                "id": "github-actions.other",
                "title": "Other",
                "summary": "Other",
                "severity": "low",
                "sources": [],
                "x-github-runners": {"labels": ["ubuntu-20.04"]}
            }),
        ];
        let index = runner_rule_index(&rules);
        assert_eq!(index.len(), 1);
        assert!(index.contains_key("ubuntu-20.04"));
        let workflow = "jobs:\n  a:\n    runs-on: Ubuntu-20.04\n  b:\n    runs-on: [self-hosted, ubuntu-20.04]\n  c:\n    runs-on: ${{ matrix.os }}\n";
        let mut findings = Vec::new();
        let mut unclassified = Vec::new();
        judge_runners(
            workflow,
            ".github/workflows/ci.yml",
            &index,
            &mut findings,
            &mut unclassified,
        )
        .unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].id,
            "github-actions.runner.ubuntu-20-04:.github/workflows/ci.yml:3"
        );
        assert_eq!(findings[0].location.line, Some(3.0));
        assert_eq!(
            findings[0].summary,
            ".github/workflows/ci.yml runs a job on Ubuntu-20.04. Retirement date 2025-04-15."
        );
        assert_eq!(unclassified.len(), 1);
        assert_eq!(unclassified[0].reference, "${{ matrix.os }}");
        assert_eq!(unclassified[0].location.line, Some(7.0));
    }
}
