//! Port of `src/answer-check/report.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

use super::scan::{AnswerCheck, AnswerFinding};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerBlockReport {
    pub number: usize,
    pub kind: String,
    pub line: i64,
    pub content_line: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub virtual_path: Option<String>,
    pub checks: Vec<AnswerCheck>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerCounts {
    pub checked: usize,
    pub with_findings: usize,
    pub skipped: usize,
    pub errors: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerReport {
    pub schema_version: String,
    pub ebb_data_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<String>,
    pub counts: AnswerCounts,
    pub blocks: Vec<AnswerBlockReport>,
}

static CONTROL_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{Cc}\p{Cf}]").expect("control pattern"));
static HTTP_URL_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^https?://[^\s<>]+$").expect("url pattern"));

pub fn inline(value: &str) -> String {
    let cleaned = CONTROL_PATTERN.replace_all(value, " ");
    let mut output = String::new();
    for character in cleaned.chars() {
        if matches!(
            character,
            '\\' | '`' | '*' | '_' | '{' | '}' | '[' | ']' | '<' | '>' | '|'
        ) {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

fn truthy_text(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|text| !text.is_empty())
}

fn render_finding(finding: &AnswerFinding) -> String {
    let references: Vec<String> = finding
        .sources
        .iter()
        .filter_map(|source| source.get("url").and_then(Value::as_str))
        .filter(|url| HTTP_URL_PATTERN.is_match(url))
        .map(|url| format!("<{url}>"))
        .collect();
    let mut advice: Vec<String> = Vec::new();
    if let Some(replacement) = truthy_text(finding.replacement.as_ref()) {
        advice.push(format!("Replacement {}", inline(replacement)));
    }
    if let Some(version) = truthy_text(finding.suggested_version.as_ref()) {
        advice.push(format!("Suggested version {}", inline(version)));
    }
    if let Some(command) = truthy_text(finding.fix_command.as_ref()) {
        advice.push(format!("Suggested command {}", inline(command)));
    }
    let mut details = vec![format!(
        "{} ({}, {})",
        inline(&finding.title),
        finding.severity,
        inline(&finding.rule_id)
    )];
    details.extend(references);
    details.extend(advice);
    format!("  - Line {} · {}", finding.line, details.join(" · "))
}

pub fn render_check(check: &AnswerCheck) -> Vec<String> {
    let reason = check
        .reason
        .as_deref()
        .filter(|reason| !reason.is_empty())
        .map(|reason| format!(" · {reason}"))
        .unwrap_or_default();
    let mut lines = vec![format!(
        "- Line {} · {}{}",
        check.line, check.outcome, reason
    )];
    lines.extend(check.findings.iter().map(render_finding));
    lines
}

pub fn render_answer_markdown(report: &AnswerReport) -> String {
    let counts = &report.counts;
    let mut lines = vec![
        "# Offing answer check".to_owned(),
        String::new(),
        format!(
            "{} checked, {} with findings, {} skipped, {} with errors · Ebb {}",
            counts.checked,
            counts.with_findings,
            counts.skipped,
            counts.errors,
            inline(&report.ebb_data_version)
        ),
    ];
    if let Some(truncated) = report
        .truncated
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        lines.push(String::new());
        lines.push(format!("Input truncated · {truncated}"));
    }
    for block in &report.blocks {
        lines.push(String::new());
        let path = block
            .virtual_path
            .as_deref()
            .filter(|value| !value.is_empty())
            .map(|path| format!(" · {}", inline(path)))
            .unwrap_or_default();
        lines.push(format!(
            "## Block {} · Line {}{}",
            block.number, block.line, path
        ));
        lines.push(String::new());
        for check in &block.checks {
            lines.extend(render_check(check));
        }
    }
    lines.join("\n")
}
