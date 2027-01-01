//! Port of `src/detectors/npm/runtime-rules.ts`.

use crate::port::detectors::npm::semver_shim;
use crate::port::required::{CoreResult, js_trim};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

const LEGACY_MAXIMUM_MAJOR: i64 = 20;
static DIRECT_MAJOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:v)?([0-9]+)(?:\.[0-9]+){0,2}$").expect("direct major"));

#[derive(Clone, Debug, Default)]
pub struct RuntimeRuleContext {
    pub ended_rules: Vec<Value>,
    pub scheduled_majors: Vec<i64>,
    pub newest_rule_major: f64,
}

fn major_of(rule: &Value) -> Option<i64> {
    rule.get("major")
        .and_then(Value::as_f64)
        .map(|value| value as i64)
}

fn rule_for_major(rules: &[Value], major: i64) -> Option<Value> {
    for rule in rules {
        if major_of(rule) == Some(major) {
            return Some(rule.clone());
        }
        if let Some(maximum) = rule.get("maximumMajor").and_then(Value::as_f64)
            && (major as f64) <= maximum
        {
            return Some(rule.clone());
        }
    }
    None
}

fn is_scheduled(rule: &Value) -> bool {
    rule.get("scheduled")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn runtime_rule_context(node_rules: &[Value]) -> RuntimeRuleContext {
    let ended_rules: Vec<Value> = node_rules
        .iter()
        .filter(|rule| !is_scheduled(rule))
        .cloned()
        .collect();
    let scheduled_majors: Vec<i64> = node_rules
        .iter()
        .filter_map(|rule| {
            if is_scheduled(rule) {
                major_of(rule)
            } else {
                None
            }
        })
        .collect();
    let newest_rule_major = ended_rules
        .iter()
        .filter_map(|rule| rule.get("major").and_then(Value::as_f64))
        .fold(0.0f64, f64::max);
    RuntimeRuleContext {
        ended_rules,
        scheduled_majors,
        newest_rule_major,
    }
}

fn runtime_majors(
    value: &str,
    newest_rule_major: f64,
    has_rule: impl Fn(i64) -> bool,
    scheduled_majors: &[i64],
) -> Vec<i64> {
    let Some(range) = semver_shim::valid_range(value) else {
        let direct = DIRECT_MAJOR.captures(js_trim(value));
        return direct
            .and_then(|found| found.get(1))
            .and_then(|part| part.as_str().parse::<i64>().ok())
            .map(|major| vec![major])
            .unwrap_or_default();
    };
    let floor = semver_shim::min_version_major(&range).unwrap_or(0) as i64;
    let newest = newest_rule_major as i64;
    let maximum = if floor > LEGACY_MAXIMUM_MAJOR {
        if has_rule(floor) {
            newest
        } else {
            LEGACY_MAXIMUM_MAJOR
        }
    } else {
        LEGACY_MAXIMUM_MAJOR
    };
    let mut ended = Vec::new();
    for major in 0..=maximum {
        if has_rule(major)
            && semver_shim::intersects(&range, &format!("{major}.x")).unwrap_or(false)
        {
            ended.push(major);
        }
    }
    let mut result = ended.clone();
    for major in scheduled_majors {
        if *major == floor
            && !ended.contains(major)
            && semver_shim::intersects(&range, &format!("{major}.x")).unwrap_or(false)
            && !semver_shim::intersects(&range, &format!(">={}.0.0", major + 1)).unwrap_or(false)
        {
            result.push(*major);
        }
    }
    result
}

pub fn matching_runtime_rules(
    value: &str,
    rules: &[Value],
    context: &RuntimeRuleContext,
    include_scheduled: bool,
) -> CoreResult<Vec<(Value, f64)>> {
    let majors = runtime_majors(
        value,
        context.newest_rule_major,
        |major| rule_for_major(&context.ended_rules, major).is_some(),
        if include_scheduled {
            &context.scheduled_majors
        } else {
            &[]
        },
    );
    let mut matched = Vec::new();
    for major in majors {
        if let Some(rule) = rule_for_major(rules, major) {
            matched.push((rule, major as f64));
        }
    }
    Ok(matched)
}
