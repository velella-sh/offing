//! Port of `src/instruction-audit/report.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

use super::discover::{Candidate, InputIssue};

pub const INSTRUCTION_AUDIT_SCHEMA_VERSION: &str = "offing.instruction-audit.v1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructionEvidence {
    pub path: String,
    pub section: Vec<String>,
    pub line: i64,
    pub kind: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructionReport {
    pub schema_version: String,
    pub ebb_data_version: String,
    pub files: Vec<Candidate>,
    pub evidence: Vec<InstructionEvidence>,
    pub issues: Vec<InputIssue>,
}

static HTTP_URL_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^https?://[^\s<>]+$").expect("url pattern"));

pub fn inline(value: &str) -> String {
    let mut cleaned = String::new();
    for character in value.chars() {
        let code = character as u32;
        if code < 32 || code == 127 {
            cleaned.push(' ');
        } else {
            cleaned.push(character);
        }
    }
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

fn non_empty(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|text| !text.is_empty())
}

pub fn evidence_line(item: &InstructionEvidence) -> String {
    let section = if item.section.is_empty() {
        String::new()
    } else {
        format!(
            " · {}",
            item.section
                .iter()
                .map(|part| inline(part))
                .collect::<Vec<_>>()
                .join(" / ")
        )
    };
    let detail = if let Some(title) = non_empty(item.title.as_ref()) {
        format!(
            " · {} ({})",
            inline(title),
            item.severity.as_deref().unwrap_or("info")
        )
    } else if let Some(reason) = non_empty(item.reason.as_ref()) {
        format!(" · {reason}")
    } else {
        String::new()
    };
    let source = item
        .source
        .as_ref()
        .and_then(|source| source.get("url"))
        .and_then(Value::as_str)
        .filter(|url| HTTP_URL_PATTERN.is_match(url))
        .map(|url| format!(" · <{url}>"))
        .unwrap_or_default();
    let remediation = non_empty(item.replacement.as_ref())
        .map(|replacement| format!(" · Replacement {}", inline(replacement)))
        .unwrap_or_default();
    format!(
        "- {}:{}{} · {} · {}{}{}{}",
        inline(&item.path),
        item.line,
        section,
        item.kind,
        item.status,
        detail,
        source,
        remediation
    )
}

pub fn render_instruction_audit(report: &InstructionReport, json: bool) -> String {
    if json {
        let mut output = serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".to_owned());
        output.push('\n');
        return output;
    }
    let findings = report
        .evidence
        .iter()
        .filter(|item| item.status == "finding")
        .count();
    let mut lines = vec![
        "# Offing instruction audit".to_owned(),
        String::new(),
        format!(
            "{} files, {} findings · Ebb {}",
            report.files.len(),
            findings,
            inline(&report.ebb_data_version)
        ),
        String::new(),
    ];
    lines.extend(report.evidence.iter().map(evidence_line));
    lines.extend(
        report
            .issues
            .iter()
            .map(|issue| format!("- {} · {}", inline(&issue.path), issue.reason)),
    );
    lines.push(String::new());
    lines.join("\n")
}
