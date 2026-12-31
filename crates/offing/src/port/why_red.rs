//! Port of `src/why-red.ts`.

use crate::port::offing_error::{
    PortError, PortResult, js_is_whitespace, js_number_to_string, js_trim, js_trim_start,
};
use crate::types::Finding;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

const MAXIMUM_BYTES: u64 = 20_000_000;
const MAXIMUM_LINE: usize = 2_000;
const MAXIMUM_EVIDENCE: usize = 300;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedCauseEvidence {
    pub file: String,
    pub position: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedCause {
    pub subject: String,
    pub evidence: RedCauseEvidence,
    pub declared_at: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceFile {
    pub file: String,
    pub contents: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub position: String,
    pub text: String,
}

fn pattern_upload() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"deprecated version of `actions/(upload-artifact|download-artifact|cache)(?:/[A-Za-z0-9_-]+)?: (v[0-9.]+)`",
        )
        .unwrap()
    })
}

fn pattern_workflow() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"The `(set-env|add-path)` command is disabled").unwrap())
}

fn pattern_brownout() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)This is a scheduled (Ubuntu|Windows Server|macOS)[ -]([0-9]+(?:\.[0-9]+)?) brownout")
            .unwrap()
    })
}

fn pattern_configuration() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"The configuration '(macos-[0-9]+(?:\.[0-9]+)?)[A-Za-z0-9_-]*-default' is not supported",
        )
        .unwrap()
    })
}

fn has_error_marker(text: &str) -> bool {
    let mut offset = 0usize;
    while let Some(found) = text[offset..].find("::error") {
        let byte = offset + found;
        let before_ok = byte == 0
            || text[..byte]
                .chars()
                .next_back()
                .is_some_and(js_is_whitespace);
        let after = &text[byte + "::error".len()..];
        if before_ok && (after.starts_with(' ') || after.starts_with(':')) {
            return true;
        }
        offset = byte + 1;
    }
    false
}

fn control_ansi_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"\p{Cc}\[[0-9;]*m").unwrap())
}

fn control_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"\p{Cc}+").unwrap())
}

pub fn slug(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|character| {
            if character == ' ' || character == '.' {
                '-'
            } else {
                character
            }
        })
        .collect()
}

fn js_slice(text: &str, limit: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().take(limit).collect();
    String::from_utf16_lossy(&units)
}

fn annotation_messages(contents: &str) -> Option<Vec<Message>> {
    if !js_trim_start(contents).starts_with('[') {
        return None;
    }
    let parsed: Value = serde_json::from_str(contents).ok()?;
    let items = parsed.as_array()?;
    let mut messages = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let Some(object) = item.as_object() else {
            continue;
        };
        if object.get("annotation_level").and_then(Value::as_str) == Some("failure")
            && let Some(message) = object.get("message").and_then(Value::as_str)
        {
            messages.push(Message {
                position: format!("annotation {}", index + 1),
                text: message.to_string(),
            });
        }
    }
    Some(messages)
}

fn split_lines(contents: &str) -> Vec<&str> {
    let bytes = contents.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(&contents[start..end]);
            start = index + 1;
        }
        index += 1;
    }
    lines.push(&contents[start..]);
    lines
}

fn error_lines(contents: &str) -> Vec<Message> {
    let mut messages = Vec::new();
    for (index, text) in split_lines(contents).into_iter().enumerate() {
        let is_error = text.contains("##[error]") || has_error_marker(text);
        if is_error && !text.contains("\u{001b}[36;1m") {
            messages.push(Message {
                position: format!("line {}", index + 1),
                text: text.to_string(),
            });
        }
    }
    messages
}

fn quoted(text: &str) -> String {
    let without_ansi = control_ansi_pattern().replace_all(text, "");
    let without_controls = control_pattern().replace_all(&without_ansi, " ");
    let removed = without_controls.replacen("##[error]", "", 1);
    let spaced = removed.replace("##[", "## [");
    let no_fences = spaced.replace("```", "");
    let trimmed = js_trim(&no_fences);
    js_slice(trimmed, MAXIMUM_EVIDENCE)
}

enum RuleMatcher {
    Artifact(String),
    WorkflowCommand(String),
    RunnerPrefix(String),
}

impl RuleMatcher {
    fn matches(&self, rule_id: &str) -> bool {
        match self {
            RuleMatcher::Artifact(name) => {
                let prefix = format!("github-actions.{name}.");
                rule_id
                    .strip_prefix(&prefix)
                    .is_some_and(|rest| !rest.starts_with("node"))
            }
            RuleMatcher::WorkflowCommand(command) => {
                rule_id == format!("github-actions.workflow-command.{command}")
            }
            RuleMatcher::RunnerPrefix(prefix) => {
                let expected = format!("github-actions.runner.{prefix}");
                rule_id
                    .strip_prefix(&expected)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
            }
        }
    }
}

fn match_removals(text: &str) -> Vec<(String, RuleMatcher)> {
    let mut matches = Vec::new();
    if let Some(captures) = pattern_upload().captures(text) {
        let name = captures
            .get(1)
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let version = captures
            .get(2)
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let subject = format!("actions/{name} {version}");
        matches.push((subject, RuleMatcher::Artifact(name)));
    }
    if let Some(captures) = pattern_workflow().captures(text) {
        let command = captures
            .get(1)
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let subject = format!("the {command} workflow command");
        matches.push((subject, RuleMatcher::WorkflowCommand(command)));
    }
    if let Some(captures) = pattern_brownout().captures(text) {
        let system = captures
            .get(1)
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let version = captures
            .get(2)
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let subject = format!("the {system} {version} runner");
        let first = system.split(' ').next().unwrap_or("");
        matches.push((
            subject,
            RuleMatcher::RunnerPrefix(format!("{}-{}", slug(first), slug(&version))),
        ));
    }
    if let Some(captures) = pattern_configuration().captures(text) {
        let label = captures
            .get(1)
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let subject = format!("the {label} runner");
        matches.push((subject, RuleMatcher::RunnerPrefix(slug(&label))));
    }
    matches
}

pub fn red_causes(files: &[EvidenceFile], findings: &[Finding]) -> Vec<RedCause> {
    let mut causes: Vec<RedCause> = Vec::new();
    for file in files {
        let messages =
            annotation_messages(&file.contents).unwrap_or_else(|| error_lines(&file.contents));
        for message in messages {
            let limited = js_slice(&message.text, MAXIMUM_LINE);
            for (subject, matcher) in match_removals(&limited) {
                if causes.iter().any(|cause| cause.subject == subject) {
                    continue;
                }
                let mut declared_at = Vec::new();
                for finding in findings {
                    if !matcher.matches(&finding.rule_id) {
                        continue;
                    }
                    let location = if finding.location.line.is_some_and(|line| line != 0.0) {
                        format!(
                            "{}:{}",
                            finding.location.path,
                            js_number_to_string(finding.location.line.unwrap_or(0.0))
                        )
                    } else {
                        finding.location.path.clone()
                    };
                    if !declared_at.contains(&location) {
                        declared_at.push(location);
                    }
                }
                causes.push(RedCause {
                    subject,
                    evidence: RedCauseEvidence {
                        file: file.file.clone(),
                        position: message.position.clone(),
                        text: quoted(&message.text),
                    },
                    declared_at,
                });
            }
        }
    }
    causes
}

pub fn read_run_evidence(paths: &[String]) -> PortResult<Vec<EvidenceFile>> {
    let mut files = Vec::with_capacity(paths.len());
    for file in paths {
        let info = std::fs::metadata(file).ok();
        let valid = info
            .as_ref()
            .is_some_and(|info| info.is_file() && info.len() <= MAXIMUM_BYTES);
        if !valid {
            return Err(PortError::offing(
                "invalid-argument",
                format!(
                    "The run log {file} must be a readable file of at most {} MB.",
                    MAXIMUM_BYTES / 1_000_000
                ),
            ));
        }
        let bytes =
            std::fs::read(file).map_err(|error| PortError::plain(format!("{error}: {file}")))?;
        files.push(EvidenceFile {
            file: file.clone(),
            contents: String::from_utf8_lossy(&bytes).into_owned(),
        });
    }
    Ok(files)
}

pub fn why_red_text(causes: &[RedCause]) -> String {
    if causes.is_empty() {
        return "Why red: unknown. No error in the given log shows that something reached its end."
            .into();
    }
    causes
        .iter()
        .map(|cause| {
            let joined = cause.declared_at.join(", ");
            let declared = if joined.is_empty() {
                "no matching finding in this checkout".into()
            } else {
                joined
            };
            [
                format!("Why red: end of life. GitHub removed {}.", cause.subject),
                format!(
                    "  Evidence: {} {}: {}",
                    cause.evidence.file, cause.evidence.position, cause.evidence.text
                ),
                format!("  Declared at: {declared}"),
            ]
            .join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
