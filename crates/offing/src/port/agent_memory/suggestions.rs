//! Port of `src/agent-memory/suggestions.ts`.

use crate::port::collation::locale_compare;
use crate::port::ebb_data::get_active_data;
use crate::port::offing_error::{PortError, PortResult};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

use super::events::{digest_json, is_record};
use super::store::{StoreOptions, read_events};

/// How many independent sessions must hit the same rule before it is worth a suggestion.
pub const MIN_SESSIONS: usize = 2;

/// The Ebb registries that hold lifecycle rules.
pub const REGISTRIES: [&str; 29] = [
    "ai-models",
    "android",
    "ci-images",
    "container",
    "cpp",
    "dart",
    "database",
    "deno",
    "distro",
    "dotnet",
    "elixir",
    "github-actions",
    "go",
    "haskell",
    "helm-charts",
    "infrastructure",
    "java",
    "kubernetes",
    "nodejs",
    "npm",
    "php",
    "python",
    "ruby",
    "rust",
    "scala",
    "serverless",
    "shell",
    "swift",
    "terraform",
];

/// What Ebb currently says about one rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleVerdict {
    pub verdict: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

pub fn is_rule(value: &Value) -> bool {
    is_record(value)
        && value.get("id").and_then(Value::as_str).is_some()
        && value.get("title").and_then(Value::as_str).is_some()
}

fn rule_field(rule: &Value, key: &str) -> Value {
    rule.get(key).cloned().unwrap_or(Value::Null)
}

fn rule_source(rule: &Value) -> Option<String> {
    rule.get("sources")
        .and_then(Value::as_array)
        .and_then(|sources| sources.first())
        .and_then(|source| source.get("url"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// The current rules for `rule_ids`; a rule Ebb no longer holds is simply absent.
pub fn current_verdicts(rule_ids: &[String]) -> PortResult<IndexMap<String, RuleVerdict>> {
    let wanted: HashSet<&str> = rule_ids.iter().map(String::as_str).collect();
    let mut found = IndexMap::new();
    let active = get_active_data().map_err(|error| PortError::plain(error.message))?;
    for name in REGISTRIES {
        if found.len() == wanted.len() {
            break;
        }
        let Ok(registry) = active.read(&format!("registry/{name}.json")) else {
            continue;
        };
        let rules: &[Value] = match registry.get("rules").and_then(Value::as_array) {
            Some(rules) => rules.as_slice(),
            None => &[],
        };
        for rule in rules.iter().filter(|rule| is_rule(rule)) {
            let Some(rule_id) = rule.get("id").and_then(Value::as_str) else {
                continue;
            };
            if !wanted.contains(rule_id) {
                continue;
            }
            let Some(title) = rule.get("title").and_then(Value::as_str) else {
                continue;
            };
            let digest_parts = Value::Array(vec![
                rule_field(rule, "event"),
                rule_field(rule, "vers"),
                rule_field(rule, "severity"),
                rule_field(rule, "replacement"),
                rule_field(rule, "deadline"),
            ]);
            found.insert(
                rule_id.to_owned(),
                RuleVerdict {
                    verdict: digest_json(&digest_parts),
                    title: title.to_owned(),
                    replacement: rule
                        .get("replacement")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    source: rule_source(rule),
                },
            );
        }
    }
    Ok(found)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub rule_id: String,
    pub sessions: usize,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

pub type VerdictReader = Box<dyn Fn(&[String]) -> PortResult<IndexMap<String, RuleVerdict>>>;

#[derive(Default)]
pub struct SuggestOptions {
    pub store: StoreOptions,
    pub verdicts: Option<VerdictReader>,
}

impl From<StoreOptions> for SuggestOptions {
    fn from(store: StoreOptions) -> Self {
        Self {
            store,
            verdicts: None,
        }
    }
}

pub struct SuggestionsResult {
    pub suggestions: Vec<Suggestion>,
    pub malformed: usize,
}

/**
 * Rules rejected in independent sessions whose Ebb verdict is still the one recorded. A changed or missing
 * verdict drops the record, so a stale suggestion never comes back. This only reads.
 */
pub fn suggestions(root: &str, options: &SuggestOptions) -> PortResult<SuggestionsResult> {
    let read = read_events(root, &options.store)?;
    let rejected: Vec<&Value> = read
        .events
        .iter()
        .filter(|event| event.get("outcome").and_then(Value::as_str) == Some("rejected"))
        .collect();
    if rejected.is_empty() {
        return Ok(SuggestionsResult {
            suggestions: Vec::new(),
            malformed: read.malformed,
        });
    }
    let rule_ids: Vec<String> = rejected
        .iter()
        .filter_map(|event| {
            event
                .get("dependency")
                .and_then(|dependency| dependency.get("ruleId"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    let current = match &options.verdicts {
        Some(reader) => reader(&rule_ids)?,
        None => current_verdicts(&rule_ids)?,
    };
    let mut sessions: HashMap<String, HashSet<String>> = HashMap::new();
    for event in rejected {
        let Some(dependency) = event.get("dependency") else {
            continue;
        };
        let Some(rule_id) = dependency.get("ruleId").and_then(Value::as_str) else {
            continue;
        };
        let recorded = dependency.get("verdict").and_then(Value::as_str);
        let current_verdict = current.get(rule_id).map(|rule| rule.verdict.as_str());
        if current_verdict != recorded {
            continue;
        }
        let Some(session_id) = event.get("sessionId").and_then(Value::as_str) else {
            continue;
        };
        sessions
            .entry(rule_id.to_owned())
            .or_default()
            .insert(session_id.to_owned());
    }
    let mut result = Vec::new();
    for (rule_id, seen) in sessions {
        let Some(rule) = current.get(&rule_id) else {
            continue;
        };
        if seen.len() < MIN_SESSIONS {
            continue;
        }
        result.push(Suggestion {
            rule_id,
            sessions: seen.len(),
            title: rule.title.clone(),
            replacement: rule.replacement.clone(),
            source: rule.source.clone(),
        });
    }
    result.sort_by(|left, right| locale_compare(&left.rule_id, &right.rule_id));
    Ok(SuggestionsResult {
        suggestions: result,
        malformed: read.malformed,
    })
}
