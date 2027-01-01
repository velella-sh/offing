//! Port of `src/self-hosted-labels.ts`.

use std::collections::HashSet;

use serde_json::Value;
use velella_ebb::registry::validate_registry_v2;

use crate::port::config::load_config;
use crate::port::detectors::github_actions_runners::{runner_labels, runner_rule_index};
use crate::port::ebb_data::load_data_file;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::offing_error::{js_join, node_fs_error};
use crate::port::required::{CoreResult, JsError, js_number, js_string};
use crate::types::{Finding, ScanFileSystem};

pub fn is_runner(finding: &Finding) -> bool {
    finding.rule_id.starts_with("github-actions.runner.")
}

fn io_error(error: std::io::Error, action: &str, path: &str) -> JsError {
    let port = node_fs_error(&error, action, path);
    JsError {
        name: port.name,
        message: port.message,
        code: port.code,
    }
}

fn read_text(path: &str) -> CoreResult<String> {
    let filesystem = NodeFileSystem;
    filesystem.read_text(path).map_err(|error| {
        let action = if error.kind() == std::io::ErrorKind::IsADirectory {
            "read"
        } else {
            "open"
        };
        io_error(error, action, path)
    })
}

fn line_text(line: Option<f64>) -> String {
    match line {
        Some(value) => js_number(value),
        None => "undefined".to_owned(),
    }
}

/// Drops the runner findings for the declared labels. It runs after detection, so a configuration change never meets
/// a cached result.
pub fn apply_self_hosted_labels(
    root: &str,
    findings: &[Finding],
    settings: Option<&Value>,
) -> CoreResult<Vec<Finding>> {
    let runners: Vec<&Finding> = findings
        .iter()
        .filter(|finding| is_runner(finding))
        .collect();
    if runners.is_empty() {
        return Ok(findings.to_vec());
    }
    // An invalid configuration file is reported by the command that loads it; here it just declares nothing.
    let config: Option<Value> = match settings {
        Some(value) if value.is_null() => load_config(Some(root)).ok().flatten(),
        Some(value) => Some(value.clone()),
        None => load_config(Some(root)).ok().flatten(),
    };
    let mut declared: HashSet<String> = HashSet::new();
    if let Some(labels) = config
        .as_ref()
        .and_then(Value::as_object)
        .and_then(|object| object.get("selfHostedLabels"))
        .filter(|value| !value.is_null())
    {
        let items = labels
            .as_array()
            .ok_or_else(|| JsError::type_error("selfHostedLabels.map is not a function"))?;
        for label in items {
            let text = label
                .as_str()
                .ok_or_else(|| JsError::type_error("label.toLowerCase is not a function"))?;
            declared.insert(text.to_lowercase());
        }
    }
    if declared.is_empty() {
        return Ok(findings.to_vec());
    }

    let data = load_data_file("registry/github-actions.json")?;
    if let Err(error) = validate_registry_v2(&data) {
        return Err(JsError::new("EbbError", error.message).with_code(error.code.as_str()));
    }
    let rules_values: &[Value] = data
        .get("rules")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let rules = runner_rule_index(rules_values);
    let mut judged: HashSet<String> = HashSet::new();
    let mut seen_paths: HashSet<&str> = HashSet::new();
    for finding in &runners {
        let path = finding.location.path.as_str();
        if !seen_paths.insert(path) {
            continue;
        }
        let file = js_join(&[root, path]);
        let contents = read_text(&file)?;
        for label in runner_labels(&contents, Some(&declared)) {
            let rule_id = js_string(
                rules
                    .get(&label.value.to_lowercase())
                    .and_then(|rule| rule.get("id")),
            );
            judged.insert(format!("{path}:{}:{rule_id}", label.line));
        }
    }
    Ok(findings
        .iter()
        .filter(|finding| {
            !is_runner(finding)
                || judged.contains(&format!(
                    "{}:{}:{}",
                    finding.location.path,
                    line_text(finding.location.line),
                    finding.rule_id
                ))
        })
        .cloned()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Severity;

    #[test]
    fn recognises_runner_findings() {
        let finding: Finding = serde_json::from_value(serde_json::json!({
            "id": "github-actions.runner.ubuntu-20-04:.github/workflows/ci.yml:3",
            "ruleId": "github-actions.runner.ubuntu-20-04",
            "detector": "github-actions",
            "title": "Retired runner",
            "summary": "summary",
            "severity": "high",
            "confidence": "exact",
            "location": { "path": ".github/workflows/ci.yml", "line": 3 },
            "sources": []
        }))
        .unwrap();
        assert!(is_runner(&finding));
        assert_eq!(finding.severity, Severity::High);
    }

    #[test]
    fn drops_findings_for_declared_labels() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let root =
            std::env::temp_dir().join(format!("offing-labels-{}-{nanos}", std::process::id()));
        let workflow_dir = root.join(".github").join("workflows");
        std::fs::create_dir_all(&workflow_dir).unwrap();
        let contents = "jobs:\n  build:\n    runs-on: ubuntu-18.04\n";
        std::fs::write(workflow_dir.join("ci.yml"), contents).unwrap();
        let line = runner_labels(contents, None)[0].line;
        let root_text = root.to_string_lossy().into_owned();
        let finding: Finding = serde_json::from_value(serde_json::json!({
            "id": format!("github-actions.runner.ubuntu-18-04:.github/workflows/ci.yml:{line}"),
            "ruleId": "github-actions.runner.ubuntu-18-04",
            "detector": "github-actions",
            "title": "Retired runner",
            "summary": "summary",
            "severity": "high",
            "confidence": "exact",
            "location": { "path": ".github/workflows/ci.yml", "line": line },
            "sources": []
        }))
        .unwrap();
        let settings = serde_json::json!({ "selfHostedLabels": ["ubuntu-18.04"] });
        let kept =
            apply_self_hosted_labels(&root_text, std::slice::from_ref(&finding), Some(&settings))
                .unwrap();
        let other = serde_json::json!({ "selfHostedLabels": ["gpu-box"] });
        let retained = apply_self_hosted_labels(&root_text, &[finding], Some(&other)).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(kept.is_empty());
        assert_eq!(retained.len(), 1);
    }
}
