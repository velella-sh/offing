//! Port of `src/instruction-audit/index.ts`.

use crate::port::agent_instructions::{SECTION_BEGIN, SECTION_END};
use crate::port::answer_check::extract::extract_answer;
use crate::port::answer_check::scan::Scanner;
use crate::port::answer_check::virtual_path::split_lines;
use crate::port::ebb_data::get_active_data;
use crate::port::offing_error::{PortError, PortResult, js_join, js_trim, js_truthy};
use crate::port::test_runners::files::read_runner_text;
use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::fs;

use super::classify::{Instruction, classify_instruction};
use super::discover::{Candidate, InputIssue, discover_instructions};
use super::report::{INSTRUCTION_AUDIT_SCHEMA_VERSION, InstructionEvidence, InstructionReport};

const MAX_INPUTS: usize = 300;

pub struct AuditScanners {
    pub snippet: Scanner,
    pub dependency: Scanner,
}

impl AuditScanners {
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
        Self {
            // Deferred seam: the check-snippet module is owned by another port task.
            snippet: Box::new(|_input| {
                Err(PortError::plain(
                    "checkSnippet is not wired into the Rust port yet",
                ))
            }),
            dependency: Box::new(|input| {
                crate::port::check_dependency::check_dependency(input)
                    .map_err(|error| PortError::plain(error.to_string()))
            }),
        }
    }
}

pub fn mask_managed(content: &str) -> String {
    let mut managed = false;
    split_lines(content)
        .into_iter()
        .map(|line| {
            if js_trim(line) == SECTION_BEGIN {
                managed = true;
            }
            if !managed {
                return line.to_owned();
            }
            if js_trim(line) == SECTION_END {
                managed = false;
            }
            String::new()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn non_empty(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

pub fn evidence_of(scan: &Value, mut item: InstructionEvidence) -> InstructionEvidence {
    item.status = "finding".to_owned();
    item.rule_id = scan
        .get("ruleId")
        .and_then(Value::as_str)
        .map(str::to_owned);
    item.title = scan.get("title").and_then(Value::as_str).map(str::to_owned);
    item.severity = non_empty(scan.get("severity"));
    item.source = scan
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|sources| sources.first())
        .filter(|source| js_truthy(source))
        .cloned();
    item.replacement = non_empty(scan.get("replacement"));
    item
}

fn base_item(file: &str, candidate: &Instruction) -> InstructionEvidence {
    InstructionEvidence {
        path: file.to_owned(),
        section: candidate.sections.clone(),
        line: candidate.line,
        kind: candidate.kind().to_owned(),
        status: "no-data".to_owned(),
        reason: None,
        rule_id: None,
        title: None,
        severity: None,
        source: None,
        replacement: None,
    }
}

fn check_package(
    candidate: &Instruction,
    item: &InstructionEvidence,
    scanners: &AuditScanners,
) -> PortResult<Vec<InstructionEvidence>> {
    let dependency = candidate
        .dependency()
        .ok_or_else(|| PortError::plain("missing dependency"))?;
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
    let findings = result
        .get("findings")
        .and_then(Value::as_array)
        .ok_or_else(|| PortError::plain("missing dependency findings"))?;
    if !findings.is_empty() {
        return Ok(findings
            .iter()
            .map(|finding| evidence_of(finding, item.clone()))
            .collect());
    }
    let mut fallback = item.clone();
    fallback.reason = result
        .get("status")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(vec![fallback])
}

fn check_snippet_candidate(
    candidate: &Instruction,
    item: &InstructionEvidence,
    scanners: &AuditScanners,
) -> PortResult<Vec<InstructionEvidence>> {
    let mut input = Map::new();
    input.insert(
        "path".to_owned(),
        Value::String(candidate.path().unwrap_or("").to_owned()),
    );
    input.insert(
        "content".to_owned(),
        Value::String(candidate.content().unwrap_or("").to_owned()),
    );
    let result = (scanners.snippet)(&Value::Object(input))?;
    let findings = result
        .get("findings")
        .and_then(Value::as_array)
        .ok_or_else(|| PortError::plain("missing snippet findings"))?;
    if findings.is_empty() {
        let mut fallback = item.clone();
        fallback.reason = Some("no-lifecycle-evidence".to_owned());
        return Ok(vec![fallback]);
    }
    let mut evidence = Vec::new();
    for finding in findings {
        let location = finding
            .get("location")
            .filter(|value| value.is_object())
            .ok_or_else(|| PortError::plain("missing finding location"))?;
        let offset = location.get("line").and_then(Value::as_f64).unwrap_or(1.0);
        let mut adjusted = item.clone();
        adjusted.line = item.line + offset as i64 - 1;
        evidence.push(evidence_of(finding, adjusted));
    }
    Ok(evidence)
}

pub fn scan_candidate(
    file: &str,
    candidate: &Instruction,
    scanners: &AuditScanners,
) -> Vec<InstructionEvidence> {
    let item = base_item(file, candidate);
    if let Some(reason) = candidate.reason() {
        let mut result = item;
        result.status = candidate.kind().to_owned();
        result.reason = Some(reason.to_owned());
        return vec![result];
    }
    let result = if candidate.kind() == "package" {
        check_package(candidate, &item, scanners)
    } else {
        check_snippet_candidate(candidate, &item, scanners)
    };
    match result {
        Ok(evidence) => evidence,
        Err(_) => {
            let mut failed = item;
            failed.status = "error".to_owned();
            failed.reason = Some("candidate-evaluation-failed".to_owned());
            vec![failed]
        }
    }
}

pub fn read_file_candidates(
    root: &str,
    path: &str,
    issues: &mut Vec<InputIssue>,
) -> Vec<Instruction> {
    let file = js_join(&[root, path]);
    let physical = fs::canonicalize(&file)
        .ok()
        .map(|resolved| resolved.to_string_lossy().into_owned());
    let content = if physical.as_deref() == Some(file.as_str()) {
        read_runner_text(&file, Some(&Value::from(1_000_000)))
            .ok()
            .flatten()
    } else {
        None
    };
    let Some(content) = content else {
        let symlink = physical.as_deref().is_some_and(|physical| physical != file);
        issues.push(InputIssue {
            path: path.to_owned(),
            reason: if symlink { "symlink" } else { "unreadable" }.to_owned(),
        });
        return Vec::new();
    };
    let parsed = extract_answer(&mask_managed(&content));
    if parsed.truncated.is_some() {
        issues.push(InputIssue {
            path: path.to_owned(),
            reason: "discovery-limit".to_owned(),
        });
    }
    parsed
        .blocks
        .iter()
        .flat_map(classify_instruction)
        .collect()
}

pub fn audit_instructions(target: &str) -> PortResult<InstructionReport> {
    audit_instructions_with(target, &AuditScanners::default_scanners())
}

pub fn audit_instructions_with(
    target: &str,
    scanners: &AuditScanners,
) -> PortResult<InstructionReport> {
    let discovery = discover_instructions(target)?;
    let root = discovery.root;
    let candidates: Vec<Candidate> = discovery.candidates;
    let mut issues = discovery.issues;
    let active = get_active_data().map_err(|error| PortError::plain(error.message))?;
    let ebb_data_version = active
        .info()
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut findings: IndexMap<String, InstructionEvidence> = IndexMap::new();
    let mut count = 0usize;
    'outer: for candidate in &candidates {
        for instruction in read_file_candidates(&root, &candidate.path, &mut issues) {
            count += 1;
            if count > MAX_INPUTS {
                issues.push(InputIssue {
                    path: candidate.path.clone(),
                    reason: "discovery-limit".to_owned(),
                });
                break 'outer;
            }
            for evidence in scan_candidate(&candidate.path, &instruction, scanners) {
                let key = serde_json::to_string(&Value::Array(vec![
                    Value::String(candidate.path.clone()),
                    Value::from(evidence.line),
                    evidence
                        .rule_id
                        .as_ref()
                        .map(|value| Value::String(value.clone()))
                        .unwrap_or(Value::Null),
                    Value::String(evidence.status.clone()),
                    evidence
                        .reason
                        .as_ref()
                        .map(|value| Value::String(value.clone()))
                        .unwrap_or(Value::Null),
                ]))
                .unwrap_or_default();
                if !findings.contains_key(&key) {
                    findings.insert(key, evidence);
                }
            }
        }
    }
    Ok(InstructionReport {
        schema_version: INSTRUCTION_AUDIT_SCHEMA_VERSION.to_owned(),
        ebb_data_version,
        files: candidates,
        evidence: findings.into_values().collect(),
        issues,
    })
}
