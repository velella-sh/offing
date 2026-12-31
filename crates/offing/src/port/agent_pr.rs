//! Port of `src/agent-pr.ts`.

use crate::port::offing_error::{js_number_to_string, js_trim};
use crate::types::Finding;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Logins that open pull requests for a coding agent, each seen authoring a public pull request.
pub const DEFAULT_AGENT_AUTHORS: [&str; 5] = [
    "Copilot",
    "google-labs-jules[bot]",
    "devin-ai-integration[bot]",
    "chatgpt-codex-connector[bot]",
    "claude[bot]",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentAttribution {
    pub signal: String,
    pub login: String,
}

const AGENT_SECTION_LIMIT: usize = 10;

pub fn cell(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                    result.push(' ');
                } else {
                    result.push('\r');
                }
            }
            '\n' => result.push(' '),
            '\\' => result.push_str("\\\\"),
            '|' => result.push_str("\\|"),
            other => result.push(other),
        }
    }
    js_trim(&result).to_string()
}

pub fn normalize_login(login: &str) -> String {
    js_trim(login)
        .strip_prefix('@')
        .unwrap_or(js_trim(login))
        .to_lowercase()
}

/// Parses the `agent-authors` input: comma-separated logins, `none`, or the known bots when empty.
pub fn parse_agent_authors(value: Option<&str>) -> BTreeSet<String> {
    let input = js_trim(value.unwrap_or(""));
    if input.is_empty() {
        return DEFAULT_AGENT_AUTHORS
            .iter()
            .map(|login| normalize_login(login))
            .collect();
    }
    if input.to_lowercase() == "none" {
        return BTreeSet::new();
    }
    input
        .split(',')
        .map(normalize_login)
        .filter(|login| !login.is_empty())
        .collect()
}

pub fn matches_agent_author(login: Option<&str>, authors: &BTreeSet<String>) -> bool {
    login.is_some_and(|login| authors.contains(&normalize_login(login)))
}

fn location_text(finding: &Finding) -> String {
    match finding.location.line {
        Some(line) => format!("{}:{}", finding.location.path, js_number_to_string(line)),
        None => finding.location.path.clone(),
    }
}

/// The comment section for an agent-authored pull request listing each introduced finding.
pub fn render_agent_section(
    findings: &[Finding],
    attribution: Option<&AgentAttribution>,
) -> Vec<String> {
    if findings.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        "## Stale choices this agent introduced".to_string(),
        String::new(),
    ];
    if let Some(attribution) = attribution {
        lines.push(format!("Agent attribution: {}.", attribution.signal));
        lines.push(String::new());
    }
    lines.push("| Location | Rule | Replacement | Evidence |".into());
    lines.push("|---|---|---|---|".into());
    for finding in findings.iter().take(AGENT_SECTION_LIMIT) {
        let source = finding.sources.first();
        let location = location_text(finding);
        let replacement = finding
            .replacement
            .as_deref()
            .map_or_else(|| "—".to_string(), cell);
        let evidence = match source {
            Some(source) => format!("[{}]({})", cell(&source.title), source.url),
            None => "—".into(),
        };
        lines.push(format!(
            "| `{}` | {} | {} | {} |",
            cell(&location),
            cell(&finding.title),
            replacement,
            evidence
        ));
    }
    if findings.len() > AGENT_SECTION_LIMIT {
        lines.push(String::new());
        lines.push(format!(
            "…and {} more; the JSON report lists every finding.",
            findings.len() - AGENT_SECTION_LIMIT
        ));
    }
    lines.push(String::new());
    lines.push("Replace these and push again; Offing will re-check.".into());
    lines.push(String::new());
    lines
}
