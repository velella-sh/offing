//! Port of `src/answer-check/scan.ts`.

use crate::port::instruction_audit::classify::{Instruction, classify_instruction};
use crate::port::offing_error::{PortError, PortResult};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::contracts::{AnswerBlock, answer_source_line};
use super::virtual_path::snippet_stage_path;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerFinding {
    pub local_line: i64,
    pub line: i64,
    pub rule_id: String,
    pub title: String,
    pub severity: String,
    pub sources: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_command: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerCheck {
    pub line: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_line: Option<i64>,
    pub outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub findings: Vec<AnswerFinding>,
}

pub type Scanner = Box<dyn Fn(&Value) -> PortResult<Value>>;

pub struct AnswerScanners {
    pub snippet: Scanner,
    pub dependency: Scanner,
}

impl AnswerScanners {
    pub fn new(
        snippet: impl Fn(&Value) -> PortResult<Value> + 'static,
        dependency: impl Fn(&Value) -> PortResult<Value> + 'static,
    ) -> Self {
        Self {
            snippet: Box::new(snippet),
            dependency: Box::new(dependency),
        }
    }

    pub fn default_scanners() -> Self {
        let dependency = std::cell::RefCell::new(
            None::<PortResult<crate::port::check_dependency::DependencyChecker>>,
        );
        Self {
            // Deferred seam: the check-snippet module is owned by another port task.
            snippet: Box::new(|_input| {
                Err(PortError::plain(
                    "checkSnippet is not wired into the Rust port yet",
                ))
            }),
            dependency: Box::new(move |input| {
                let mut slot = dependency.borrow_mut();
                if slot.is_none() {
                    *slot = Some(crate::port::check_dependency::bundled_dependency_checker());
                }
                match slot.as_ref() {
                    Some(Ok(checker)) => checker(input),
                    Some(Err(error)) => Err(error.clone()),
                    None => Err(PortError::plain("dependency checker unavailable")),
                }
            }),
        }
    }
}

fn non_empty_string(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn evidence(finding: &Value, local_line: i64, block: &AnswerBlock) -> AnswerFinding {
    let text = |key: &str| {
        finding
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    AnswerFinding {
        local_line,
        line: answer_source_line(block, local_line),
        rule_id: text("ruleId"),
        title: text("title"),
        severity: text("severity"),
        sources: finding
            .get("sources")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        replacement: non_empty_string(finding.get("replacement")),
        suggested_version: non_empty_string(finding.get("suggestedVersion")),
        fix_command: non_empty_string(finding.get("fixCommand")),
    }
}

fn unsupported(line: i64, reason: &str, local_line: Option<i64>) -> AnswerCheck {
    AnswerCheck {
        line,
        local_line,
        outcome: "unsupported".to_owned(),
        reason: Some(reason.to_owned()),
        findings: Vec::new(),
    }
}

fn evaluation_failed(line: i64, local_line: i64) -> AnswerCheck {
    AnswerCheck {
        line,
        local_line: Some(local_line),
        outcome: "error".to_owned(),
        reason: Some("evaluation-failed".to_owned()),
        findings: Vec::new(),
    }
}

fn scan_package(
    candidate: &Instruction,
    dependency: &Value,
    local_line: i64,
    block: &AnswerBlock,
    scanners: &AnswerScanners,
) -> PortResult<AnswerCheck> {
    let mut input = Map::new();
    input.insert(
        "purl".to_owned(),
        dependency.get("purl").cloned().unwrap_or(Value::Null),
    );
    if let Some(version) = dependency
        .get("version")
        .and_then(Value::as_str)
        .filter(|version| !version.is_empty())
    {
        input.insert("version".to_owned(), Value::String(version.to_owned()));
    }
    let result = (scanners.dependency)(&Value::Object(input))?;
    let status = result
        .get("status")
        .and_then(Value::as_str)
        .ok_or_else(|| PortError::plain("missing dependency status"))?;
    let outcome = match status {
        "affected" => "finding",
        "not-affected" => "checked",
        other => other,
    };
    let items = result
        .get("findings")
        .and_then(Value::as_array)
        .ok_or_else(|| PortError::plain("missing dependency findings"))?;
    let findings = items
        .iter()
        .map(|item| evidence(item, local_line, block))
        .collect();
    Ok(AnswerCheck {
        line: candidate.line,
        local_line: Some(local_line),
        outcome: outcome.to_owned(),
        reason: None,
        findings,
    })
}

fn scan_snippet_candidate(
    candidate: &Instruction,
    path: &str,
    content: &str,
    local_line: i64,
    block: &AnswerBlock,
    scanners: &AnswerScanners,
) -> PortResult<AnswerCheck> {
    let mut input = Map::new();
    input.insert("path".to_owned(), Value::String(path.to_owned()));
    input.insert("content".to_owned(), Value::String(content.to_owned()));
    let result = (scanners.snippet)(&Value::Object(input))?;
    let items = result
        .get("findings")
        .and_then(Value::as_array)
        .ok_or_else(|| PortError::plain("missing snippet findings"))?;
    let mut findings = Vec::new();
    for item in items {
        let location = item
            .get("location")
            .filter(|value| value.is_object())
            .ok_or_else(|| PortError::plain("missing finding location"))?;
        let offset = location.get("line").and_then(Value::as_f64).unwrap_or(1.0);
        findings.push(evidence(item, local_line + offset as i64 - 1, block));
    }
    if findings.is_empty() {
        return Ok(AnswerCheck {
            line: candidate.line,
            local_line: Some(local_line),
            outcome: "checked".to_owned(),
            reason: Some("no-lifecycle-evidence".to_owned()),
            findings,
        });
    }
    Ok(AnswerCheck {
        line: candidate.line,
        local_line: Some(local_line),
        outcome: "finding".to_owned(),
        reason: None,
        findings,
    })
}

fn scan_candidate(
    block: &AnswerBlock,
    candidate: &Instruction,
    scanners: &AnswerScanners,
) -> AnswerCheck {
    let line = candidate.line;
    let local_line = std::cmp::max(1, line - block.content_line + 1);
    if let Some(reason) = candidate.reason() {
        let detail_line = if line < block.content_line {
            None
        } else {
            Some(local_line)
        };
        return unsupported(line, reason, detail_line);
    }
    let result = (|| -> PortResult<AnswerCheck> {
        if candidate.kind() == "package" {
            let dependency = candidate
                .dependency()
                .ok_or_else(|| PortError::plain("missing dependency"))?;
            return scan_package(candidate, dependency, local_line, block, scanners);
        }
        let path = if candidate.kind() == "runtime" {
            candidate.path().map(str::to_owned)
        } else {
            snippet_stage_path(
                block.language.as_deref().unwrap_or(""),
                candidate.path().unwrap_or(""),
                candidate.content().unwrap_or(""),
            )
        };
        let Some(path) = path else {
            return Ok(unsupported(
                line,
                "unsupported-virtual-file",
                Some(local_line),
            ));
        };
        scan_snippet_candidate(
            candidate,
            &path,
            candidate.content().unwrap_or(""),
            local_line,
            block,
            scanners,
        )
    })();
    match result {
        Ok(check) => check,
        Err(_) => evaluation_failed(line, local_line),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScannedBlock {
    pub checks: Vec<AnswerCheck>,
    pub truncated: bool,
}

pub fn scan_answer_block(
    block: &AnswerBlock,
    limit: usize,
    scanners: Option<&AnswerScanners>,
) -> ScannedBlock {
    if let Some(reason) = &block.reason {
        return ScannedBlock {
            checks: vec![unsupported(block.line, reason, None)],
            truncated: false,
        };
    }
    let candidates = classify_instruction(block);
    let default_scanners;
    let scanners = match scanners {
        Some(scanners) => scanners,
        None => {
            default_scanners = AnswerScanners::default_scanners();
            &default_scanners
        }
    };
    let mut checks: Vec<AnswerCheck> = candidates
        .iter()
        .take(limit)
        .map(|candidate| scan_candidate(block, candidate, scanners))
        .collect();
    if checks.is_empty() {
        checks.push(unsupported(block.line, "no-recognized-command", None));
    }
    ScannedBlock {
        checks,
        truncated: candidates.len() > limit,
    }
}
