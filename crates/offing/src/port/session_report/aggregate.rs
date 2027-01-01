//! Port of `src/session-report/aggregate.ts`.

use crate::port::agent_memory::events::{is_agent_event, parse_js_time_ms};
use crate::port::collation::locale_compare;
use indexmap::IndexMap;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

use super::contracts::{
    SESSION_REPORT_SCHEMA_VERSION, SessionChecks, SessionCounts, SessionCoverage, SessionReport,
    SessionRule,
};
use super::redact::{public_token, session_label};

pub struct SessionInput {
    pub project_id: String,
    pub session_id: String,
    /// The reader's events, in any order and possibly repeated.
    pub events: Vec<Value>,
    /// Records the reader could not parse.
    pub malformed: Option<usize>,
    /// Rules the project's memory currently suggests.
    pub suggested_rules: Option<Vec<String>>,
}

fn event_text<'a>(event: &'a Value, key: &str) -> Option<&'a str> {
    event.get(key).and_then(Value::as_str)
}

fn time_ms(event: &Value) -> f64 {
    event_text(event, "at")
        .and_then(parse_js_time_ms)
        .map(|value| value as f64)
        .unwrap_or(f64::NAN)
}

pub fn time(event: &Value) -> f64 {
    time_ms(event)
}

fn event_id(event: &Value) -> &str {
    event_text(event, "eventId").unwrap_or("")
}

fn change_or_event_id(event: &Value) -> &str {
    event_text(event, "changeId").unwrap_or_else(|| event_id(event))
}

/// This session's events, oldest first, one per event ID.
pub fn session_events(input: &SessionInput) -> (Vec<Value>, usize, usize) {
    let valid: Vec<&Value> = input
        .events
        .iter()
        .filter(|event| is_agent_event(event))
        .collect();
    let mut own: Vec<Value> = valid
        .iter()
        .filter(|event| {
            event_text(event, "projectId") == Some(input.project_id.as_str())
                && event_text(event, "sessionId") == Some(input.session_id.as_str())
        })
        .map(|event| (*event).clone())
        .collect();
    own.sort_by(|left, right| {
        let left_time = time_ms(left);
        let right_time = time_ms(right);
        let time_order = if left_time.is_nan() || right_time.is_nan() {
            std::cmp::Ordering::Equal
        } else if left_time < right_time {
            std::cmp::Ordering::Less
        } else if left_time > right_time {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        };
        time_order.then_with(|| locale_compare(event_id(left), event_id(right)))
    });
    let mut seen = HashSet::new();
    let mut unique = Vec::new();
    for event in own.iter() {
        let id = event_id(event).to_owned();
        if seen.insert(id) {
            unique.push(event.clone());
        }
    }
    let duplicates = own.len() - unique.len();
    let malformed = input.malformed.unwrap_or(0) + input.events.len() - valid.len();
    (unique, duplicates, malformed)
}

/// A change with any rejection counts as rejected, however many events it produced.
pub fn check_counts(events: &[Value]) -> SessionChecks {
    let mut changes: HashMap<String, String> = HashMap::new();
    for event in events {
        if event_text(event, "action") != Some("edit") {
            continue;
        }
        let Some(outcome) = event_text(event, "outcome") else {
            continue;
        };
        let key = change_or_event_id(event).to_owned();
        if changes.get(&key).map(String::as_str) != Some("rejected") {
            changes.insert(key, outcome.to_owned());
        }
    }
    let count = |wanted: &str| {
        changes
            .values()
            .filter(|outcome| outcome.as_str() == wanted)
            .count()
    };
    SessionChecks {
        passed: count("passed"),
        rejected: count("rejected"),
        no_data: count("no-data"),
        unsupported: count("unsupported"),
        error: count("error"),
    }
}

#[derive(Clone, Debug)]
pub struct RuleState {
    pub changes: HashSet<String>,
    pub rejected_at: f64,
    pub fixed: bool,
}

/// A rule is fixed only by a pass that names it and is strictly later than its last rejection.
pub fn rule_states(events: &[Value]) -> IndexMap<String, RuleState> {
    let mut rules: IndexMap<String, RuleState> = IndexMap::new();
    for event in events {
        let Some(rule_id) = event
            .get("dependency")
            .and_then(|dependency| dependency.get("ruleId"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let outcome = event_text(event, "outcome");
        if outcome == Some("rejected") {
            let key = change_or_event_id(event).to_owned();
            if let Some(state) = rules.get_mut(rule_id) {
                state.changes.insert(key);
                state.rejected_at = time_ms(event);
                state.fixed = false;
            } else {
                let mut changes = HashSet::new();
                changes.insert(key);
                rules.insert(
                    rule_id.to_owned(),
                    RuleState {
                        changes,
                        rejected_at: time_ms(event),
                        fixed: false,
                    },
                );
            }
        } else if outcome == Some("passed")
            && let Some(state) = rules.get_mut(rule_id)
            && time_ms(event) > state.rejected_at
        {
            state.fixed = true;
        }
    }
    rules
}

pub fn aggregate_session(input: &SessionInput) -> SessionReport {
    let (events, duplicates, malformed) = session_events(input);
    let suggested: HashSet<&str> = input
        .suggested_rules
        .as_ref()
        .map(|rules| rules.iter().map(String::as_str).collect())
        .unwrap_or_default();
    let mut states: Vec<(String, RuleState)> = rule_states(&events).into_iter().collect();
    states.sort_by(|(left, _), (right, _)| locale_compare(left, right));
    let rules: Vec<SessionRule> = states
        .into_iter()
        .map(|(rule_id, state)| SessionRule {
            rule_id: public_token(&rule_id),
            rejections: state.changes.len(),
            status: if state.fixed { "fixed" } else { "remaining" }.to_owned(),
            suggested: suggested.contains(rule_id.as_str()),
        })
        .collect();
    // A resumed session records edits after its end, so only a trailing end closes it.
    let closed = events.last().and_then(|event| event_text(event, "action")) == Some("session-end");
    let status = if events.is_empty() {
        "no-events"
    } else if closed {
        "closed"
    } else {
        "open"
    };
    let unattributed = events
        .iter()
        .filter(|event| {
            event_text(event, "action") == Some("edit") && event.get("dependency").is_none()
        })
        .count();
    let checks = check_counts(&events);
    let counts = SessionCounts {
        preventions: rules.iter().map(|rule| rule.rejections).sum(),
        suggestions: rules.iter().filter(|rule| rule.suggested).count(),
        confirmed_fixes: rules.iter().filter(|rule| rule.status == "fixed").count(),
        remaining: rules
            .iter()
            .filter(|rule| rule.status == "remaining")
            .count(),
    };
    let mut data_versions: Vec<String> = Vec::new();
    let mut seen_versions = HashSet::new();
    for event in &events {
        let token = public_token(event_text(event, "dataVersion").unwrap_or(""));
        if seen_versions.insert(token.clone()) {
            data_versions.push(token);
        }
    }
    data_versions.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    SessionReport {
        schema_version: SESSION_REPORT_SCHEMA_VERSION.to_owned(),
        session: session_label(&input.session_id),
        status: status.to_owned(),
        coverage: SessionCoverage {
            events: events.len(),
            duplicates,
            unattributed,
            malformed,
        },
        checks,
        counts,
        rules,
        data_versions,
    }
}
