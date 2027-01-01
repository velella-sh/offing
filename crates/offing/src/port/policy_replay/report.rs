//! Port of `src/policy-replay/report.ts`.

use std::collections::HashSet;
use std::fs;

use serde_json::{Map, Value, json};

use crate::port::campaign::document::schema::{SchemaSet, first_error};
use crate::port::required::{CoreResult, JsError, js_string};

const POLICY_REPLAY_SCHEMA: &str =
    include_str!("../../../../../schemas/policy-replay.v1.schema.json");

fn is_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|number| number != 0.0 && !number.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn value_field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object().and_then(|object| object.get(key))
}

fn count_state(outcomes: &[Value], state: &str) -> u64 {
    outcomes
        .iter()
        .filter(|outcome| value_field(outcome, "state").and_then(Value::as_str) == Some(state))
        .count() as u64
}

fn wording_finding_id(finding: &Value) -> String {
    match value_field(finding, "id") {
        Some(Value::String(id)) => id.clone(),
        None => "undefined".into(),
        Some(value) => js_string(Some(value)),
    }
}

fn count_findings(evaluated: &[&Value]) -> Value {
    let mut seen: HashSet<String> = HashSet::new();
    let mut introduced = 0u64;
    let mut existing = 0u64;
    let mut repeated = 0u64;
    let mut fixable = 0u64;
    let mut resolved = 0u64;
    for outcome in evaluated {
        let current = value_field(outcome, "evidence").unwrap_or(&Value::Null);
        let introduced_items = value_field(current, "introduced").and_then(Value::as_array);
        let existing_items = value_field(current, "existing").and_then(Value::as_array);
        let resolved_items = value_field(current, "resolved").and_then(Value::as_array);
        introduced += introduced_items.map_or(0, Vec::len) as u64;
        existing += existing_items.map_or(0, Vec::len) as u64;
        resolved += resolved_items.map_or(0, Vec::len) as u64;
        for finding in introduced_items
            .into_iter()
            .flatten()
            .chain(existing_items.into_iter().flatten())
        {
            let id = wording_finding_id(finding);
            if !seen.insert(id) {
                repeated += 1;
            }
            if is_truthy(value_field(finding, "fixable")) {
                fixable += 1;
            }
        }
    }
    json!({
        "introduced": introduced,
        "existing": existing,
        "repeated": repeated,
        "fixable": fixable,
        "resolved": resolved,
    })
}

fn policy_suggestion(benchmark: &Value) -> Value {
    let counts = value_field(benchmark, "counts").unwrap_or(&Value::Null);
    let stop_reason = value_field(benchmark, "stopReason").and_then(Value::as_str);
    let incomplete = stop_reason != Some("complete")
        || value_field(counts, "evaluated").and_then(Value::as_f64) == Some(0.0)
        || is_truthy(value_field(counts, "errors"))
        || is_truthy(value_field(counts, "unknown"))
        || is_truthy(value_field(counts, "noData"))
        || is_truthy(value_field(counts, "unsupported"));
    if incomplete {
        return json!({
            "mode": "observe",
            "reason": "Review incomplete coverage before enabling a blocking policy.",
        });
    }
    let protects = value_field(counts, "policies")
        .and_then(Value::as_array)
        .is_some_and(|policies| {
            policies.iter().any(|entry| {
                let policy = value_field(entry, "policy").unwrap_or(&Value::Null);
                let mode = value_field(policy, "mode").and_then(Value::as_str);
                let blocked = value_field(entry, "blocked")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                mode == Some("protect") && blocked > 0.0
            })
        });
    if protects {
        json!({
            "mode": "protect",
            "reason": "Protect would stop introduced risks while leaving existing risks visible.",
        })
    } else {
        json!({
            "mode": "observe",
            "reason": "The sample did not demonstrate a Protect block.",
        })
    }
}

/// ```typescript
/// makeReplayReport(provenance: ReplayProvenance, policies: readonly ReplayPolicy[], run: ReplayRun)
/// ```
pub fn make_replay_report(
    provenance: &Value,
    policies: &[Value],
    run: &Value,
) -> CoreResult<Value> {
    let outcomes = value_field(run, "outcomes")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let evaluated: Vec<&Value> = outcomes
        .iter()
        .filter(|outcome| {
            value_field(outcome, "state").and_then(Value::as_str) == Some("evaluated")
        })
        .collect();
    let policy_counts: Vec<Value> = policies
        .iter()
        .map(|policy| {
            let policy_id = value_field(policy, "id");
            let blocked = evaluated
                .iter()
                .filter(|outcome| {
                    value_field(outcome, "decisions")
                        .and_then(Value::as_array)
                        .is_some_and(|decisions| {
                            decisions.iter().any(|entry| {
                                let decision =
                                    value_field(entry, "decision").unwrap_or(&Value::Null);
                                let decision_policy =
                                    value_field(decision, "policy").unwrap_or(&Value::Null);
                                let same_id = match (value_field(decision_policy, "id"), policy_id)
                                {
                                    (None, None) => true,
                                    (Some(left), Some(right)) => strict_scalar_equal(left, right),
                                    _ => false,
                                };
                                same_id
                                    && value_field(decision, "status").and_then(Value::as_str)
                                        == Some("policy-fail")
                            })
                        })
                })
                .count() as u64;
            json!({"policy": policy, "blocked": blocked})
        })
        .collect();
    let benchmark = json!({
        "provenance": provenance,
        "counts": {
            "evaluated": evaluated.len() as u64,
            "unknown": count_state(outcomes, "unknown"),
            "excluded": count_state(outcomes, "excluded"),
            "noData": count_state(outcomes, "no-data"),
            "unsupported": count_state(outcomes, "unsupported"),
            "errors": count_state(outcomes, "error"),
            "pending": count_state(outcomes, "pending"),
            "policies": policy_counts,
        },
        "timing": value_field(run, "timing").cloned().unwrap_or(Value::Null),
        "stopReason": value_field(run, "stopReason").cloned().unwrap_or(Value::Null),
    });
    let samples: Vec<Value> = outcomes
        .iter()
        .map(|outcome| {
            if value_field(outcome, "state").and_then(Value::as_str) == Some("evaluated") {
                let mut map = Map::new();
                map.insert("state".into(), json!("evaluated"));
                if let Some(sample) = value_field(outcome, "sample") {
                    map.insert("sample".into(), sample.clone());
                }
                if let Some(decisions) = value_field(outcome, "decisions") {
                    map.insert("decisions".into(), decisions.clone());
                }
                Value::Object(map)
            } else {
                outcome.clone()
            }
        })
        .collect();
    Ok(json!({
        "schemaVersion": "offing.policy-replay.v1",
        "timeBasis": "current-policy-on-historical-code",
        "replayBenchmark": benchmark,
        "findings": count_findings(&evaluated),
        "samples": samples,
        "suggestion": policy_suggestion(&benchmark),
    }))
}

/// ```typescript
/// renderReplayMarkdown(report: ReplayReport): string
/// ```
pub fn render_replay_markdown(report: &Value) -> CoreResult<String> {
    let benchmark = value_field(report, "replayBenchmark").unwrap_or(&Value::Null);
    let counts = value_field(benchmark, "counts").unwrap_or(&Value::Null);
    let provenance = value_field(benchmark, "provenance").unwrap_or(&Value::Null);
    let timing = value_field(benchmark, "timing").unwrap_or(&Value::Null);
    let stop_reason = value_field(benchmark, "stopReason");
    let evaluated = value_field(counts, "evaluated");
    let evaluated_truthy = is_truthy(evaluated);
    let mut rows = Vec::new();
    if let Some(policies) = value_field(counts, "policies").and_then(Value::as_array) {
        for entry in policies {
            let policy = value_field(entry, "policy").unwrap_or(&Value::Null);
            let blocked = js_string(value_field(entry, "blocked"));
            let would_block = if evaluated_truthy {
                format!("{blocked}/{}", js_string(evaluated))
            } else {
                "n/a".into()
            };
            rows.push(format!(
                "| {} | {would_block} |",
                js_string(value_field(policy, "id"))
            ));
        }
    }
    let suggestion = value_field(report, "suggestion").unwrap_or(&Value::Null);
    let median = match value_field(timing, "medianMs") {
        None | Some(Value::Null) => "n/a".to_owned(),
        Some(value) => js_string(Some(value)),
    };
    let p95 = match value_field(timing, "p95Ms") {
        None | Some(Value::Null) => "n/a".to_owned(),
        Some(value) => js_string(Some(value)),
    };
    let mut lines = vec![
        "# Offing policy replay".to_owned(),
        String::new(),
        "Today's pinned policy and Ebb data applied to historical code.".to_owned(),
        format!(
            "Evaluation: {} · Offing {} · Ebb {}",
            js_string(value_field(provenance, "evaluatedAt")),
            js_string(value_field(provenance, "engineVersion")),
            js_string(value_field(provenance, "ebbDataVersion")),
        ),
        String::new(),
        "| Policy | Would block |".to_owned(),
        "| --- | ---: |".to_owned(),
    ];
    lines.extend(rows);
    lines.extend([
        String::new(),
        format!(
            "Evaluated: {} · Unknown: {} · Excluded: {} · No data: {}",
            js_string(evaluated),
            js_string(value_field(counts, "unknown")),
            js_string(value_field(counts, "excluded")),
            js_string(value_field(counts, "noData")),
        ),
        format!(
            "Unsupported: {} · Errors: {} · Pending: {} · Stop: {}",
            js_string(value_field(counts, "unsupported")),
            js_string(value_field(counts, "errors")),
            js_string(value_field(counts, "pending")),
            js_string(stop_reason),
        ),
        format!(
            "Scans: {} · Cache hits: {} · Median: {median} ms · p95: {p95} ms",
            js_string(value_field(timing, "scanned")),
            js_string(value_field(timing, "cacheHits")),
        ),
        String::new(),
        format!(
            "Suggested mode: {}. {}",
            js_string(value_field(suggestion, "mode")),
            js_string(value_field(suggestion, "reason")),
        ),
    ]);
    Ok(lines.join("\n"))
}

fn strict_scalar_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Null, Value::Null)
        | (Value::Bool(_), Value::Bool(_))
        | (Value::String(_), Value::String(_)) => left == right,
        _ => false,
    }
}

fn option_scalar_equal(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => strict_scalar_equal(left, right),
        _ => false,
    }
}

fn deep_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|(left, right)| deep_equal(left, right))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| deep_equal(value, other)))
        }
        _ => left == right,
    }
}

fn option_deep_equal(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => deep_equal(left, right),
        _ => false,
    }
}

/// ```typescript
/// sampleSignature(report: ReplayReport)
/// ```
pub fn sample_signature(report: &Value) -> Value {
    let samples = value_field(report, "samples")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Value::Array(
        samples
            .iter()
            .map(|entry| {
                let sample = value_field(entry, "sample").cloned().unwrap_or(Value::Null);
                let state = value_field(entry, "state").cloned().unwrap_or(Value::Null);
                json!([sample, state])
            })
            .collect(),
    )
}

fn replay_reason(message: &str) -> Value {
    json!({"comparable": false, "reason": message})
}

fn policy_list(report: &Value) -> Vec<Value> {
    value_field(report, "replayBenchmark")
        .and_then(|benchmark| value_field(benchmark, "counts"))
        .and_then(|counts| value_field(counts, "policies"))
        .and_then(Value::as_array)
        .map(|policies| {
            policies
                .iter()
                .map(|entry| value_field(entry, "policy").cloned().unwrap_or(Value::Null))
                .collect()
        })
        .unwrap_or_default()
}

/// ```typescript
/// compareSavedReplay(current: ReplayReport, path: string)
/// ```
pub fn compare_saved_replay(current: &Value, path: &str) -> CoreResult<Value> {
    let raw = match fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
    {
        Some(value) => value,
        None => {
            return Ok(replay_reason(
                "The comparison report could not be read as JSON.",
            ));
        }
    };
    let Some(prior) = parse_replay(&raw)? else {
        return Ok(replay_reason(
            "The comparison report does not match the replay v1 schema.",
        ));
    };
    let before = value_field(
        value_field(&prior, "replayBenchmark").unwrap_or(&Value::Null),
        "provenance",
    )
    .unwrap_or(&Value::Null);
    let after = value_field(
        value_field(current, "replayBenchmark").unwrap_or(&Value::Null),
        "provenance",
    )
    .unwrap_or(&Value::Null);
    if !option_scalar_equal(
        value_field(before, "evaluatedAt"),
        value_field(after, "evaluatedAt"),
    ) || !option_scalar_equal(
        value_field(before, "ebbDataVersion"),
        value_field(after, "ebbDataVersion"),
    ) || !option_scalar_equal(
        value_field(before, "scanConfigDigest"),
        value_field(after, "scanConfigDigest"),
    ) {
        return Ok(replay_reason(
            "Evaluation time, Ebb data or scan configuration differs.",
        ));
    }
    if !option_deep_equal(
        value_field(before, "selection"),
        value_field(after, "selection"),
    ) || !deep_equal(&sample_signature(&prior), &sample_signature(current))
    {
        return Ok(replay_reason(
            "The selected history, immutable ranges or evaluated coverage differs.",
        ));
    }
    let changed = [
        !option_scalar_equal(
            value_field(before, "engineVersion"),
            value_field(after, "engineVersion"),
        ),
        !option_scalar_equal(
            value_field(before, "baselineDigest"),
            value_field(after, "baselineDigest"),
        ),
        !option_scalar_equal(
            value_field(before, "policyDigest"),
            value_field(after, "policyDigest"),
        ) || !deep_equal(
            &Value::Array(policy_list(&prior)),
            &Value::Array(policy_list(current)),
        ),
    ];
    if changed.iter().filter(|changed| **changed).count() > 1 {
        return Ok(replay_reason(
            "Multiple comparison inputs changed: isolate engine, baseline or policy.",
        ));
    }
    let before_counts = value_field(
        value_field(&prior, "replayBenchmark").unwrap_or(&Value::Null),
        "counts",
    )
    .cloned()
    .unwrap_or(Value::Null);
    let after_counts = value_field(
        value_field(current, "replayBenchmark").unwrap_or(&Value::Null),
        "counts",
    )
    .cloned()
    .unwrap_or(Value::Null);
    Ok(json!({
        "comparable": true,
        "reason": "The evaluated inputs share a common basis.",
        "before": before_counts,
        "after": after_counts,
    }))
}

/// ```typescript
/// parseReplay(value: unknown): Promise<ReplayReport | undefined>
/// ```
pub fn parse_replay(value: &Value) -> CoreResult<Option<Value>> {
    let schema: Value = serde_json::from_str(POLICY_REPLAY_SCHEMA)
        .map_err(|error| JsError::error(error.to_string()))?;
    if !schema.is_object() {
        return Err(JsError::error(
            "The packaged policy replay schema must be an object.",
        ));
    }
    let schemas = SchemaSet::new(&[("policy-replay", POLICY_REPLAY_SCHEMA)]);
    if first_error(&schemas, &schema, value, false).is_some() {
        Ok(None)
    } else {
        Ok(Some(value.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::node_file_system::NodeFileSystem;
    use crate::types::ScanFileSystem;
    use serde_json::json;

    fn sample_run() -> Value {
        json!({
            "timing": {
                "scanned": 2,
                "cacheHits": 1,
                "medianMs": 12.5,
                "p95Ms": 20,
                "runner": {"platform": "linux", "arch": "x64", "node": "v24"}
            },
            "stopReason": "complete",
            "outcomes": [
                {
                    "state": "unknown",
                    "sample": {
                        "id": "s0",
                        "unit": {"kind": "commit", "head": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                        "state": "unknown",
                        "reason": "root-commit"
                    }
                },
                {
                    "state": "evaluated",
                    "sample": {
                        "id": "s1",
                        "unit": {"kind": "commit", "head": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},
                        "state": "ready",
                        "revisions": {
                            "base": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                            "head": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                        }
                    },
                    "evidence": {
                        "introduced": [{"id": "a", "fixable": true}, {"id": "b", "fixable": false}],
                        "existing": [{"id": "b", "fixable": false}, {"id": "c", "fixable": true}],
                        "resolved": [{"id": "d"}]
                    },
                    "decisions": [
                        {
                            "policy": {"id": "observe", "mode": "observe"},
                            "decision": {"policy": {"id": "observe", "mode": "observe"}, "status": "policy-fail"}
                        },
                        {
                            "policy": {"id": "protect", "mode": "protect"},
                            "decision": {"policy": {"id": "protect", "mode": "protect"}, "status": "policy-fail"}
                        }
                    ]
                }
            ]
        })
    }

    fn provenance() -> Value {
        json!({
            "evaluatedAt": "2026-12-28T00:00:00Z",
            "engineVersion": "0.1.9",
            "ebbDataVersion": "ebb",
            "scanConfigDigest": "cfg",
            "selection": {"kind": "local", "tip": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "last": 5}
        })
    }

    #[test]
    fn builds_counts_findings_and_suggestion() {
        let policies = vec![
            json!({"id": "observe", "mode": "observe"}),
            json!({"id": "protect", "mode": "protect"}),
        ];
        let report = make_replay_report(&provenance(), &policies, &sample_run()).unwrap();
        assert_eq!(report["schemaVersion"], json!("offing.policy-replay.v1"));
        assert_eq!(report["findings"]["introduced"], json!(2));
        assert_eq!(report["findings"]["existing"], json!(2));
        assert_eq!(report["findings"]["repeated"], json!(1));
        assert_eq!(report["findings"]["fixable"], json!(2));
        assert_eq!(report["findings"]["resolved"], json!(1));
        assert_eq!(
            report["replayBenchmark"]["counts"]["policies"][1],
            json!({"policy": {"id": "protect", "mode": "protect"}, "blocked": 1})
        );
        assert_eq!(report["suggestion"]["mode"], json!("observe"));
        assert_eq!(
            report["suggestion"]["reason"],
            json!("Review incomplete coverage before enabling a blocking policy.")
        );
        assert_eq!(report["samples"][0], sample_run()["outcomes"][0]);
        assert_eq!(
            report["samples"][1],
            json!({
                "state": "evaluated",
                "sample": sample_run()["outcomes"][1]["sample"],
                "decisions": sample_run()["outcomes"][1]["decisions"]
            })
        );
        assert!(report["samples"][1].get("evidence").is_none());
    }

    #[test]
    fn renders_markdown_with_exact_text() {
        let report = make_replay_report(
            &provenance(),
            &[json!({"id": "observe", "mode": "observe"})],
            &sample_run(),
        )
        .unwrap();
        let markdown = render_replay_markdown(&report).unwrap();
        assert_eq!(
            markdown,
            [
                "# Offing policy replay",
                "",
                "Today's pinned policy and Ebb data applied to historical code.",
                "Evaluation: 2026-12-28T00:00:00Z · Offing 0.1.9 · Ebb ebb",
                "",
                "| Policy | Would block |",
                "| --- | ---: |",
                "| observe | 1/1 |",
                "",
                "Evaluated: 1 · Unknown: 1 · Excluded: 0 · No data: 0",
                "Unsupported: 0 · Errors: 0 · Pending: 0 · Stop: complete",
                "Scans: 2 · Cache hits: 1 · Median: 12.5 ms · p95: 20 ms",
                "",
                "Suggested mode: observe. Review incomplete coverage before enabling a blocking policy.",
            ]
            .join("\n")
        );
    }

    fn valid_report(engine: &str, baseline: Option<&str>, policy_digest: Option<&str>) -> Value {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let mut provenance_value = json!({
            "evaluatedAt": "2026-12-28T00:00:00Z",
            "engineVersion": engine,
            "ebbDataVersion": "ebb",
            "scanConfigDigest": "cfg",
            "selection": {"kind": "local", "tip": head, "last": 5}
        });
        if let Some(baseline) = baseline {
            provenance_value["baselineDigest"] = json!(baseline);
        }
        if let Some(policy) = policy_digest {
            provenance_value["policyDigest"] = json!(policy);
        }
        json!({
            "schemaVersion": "offing.policy-replay.v1",
            "timeBasis": "current-policy-on-historical-code",
            "replayBenchmark": {
                "provenance": provenance_value,
                "counts": {
                    "evaluated": 1,
                    "unknown": 0,
                    "excluded": 0,
                    "noData": 0,
                    "unsupported": 0,
                    "errors": 0,
                    "pending": 0,
                    "policies": [{"policy": {"id": "observe", "mode": "observe"}, "blocked": 0}]
                },
                "timing": {
                    "scanned": 1,
                    "cacheHits": 0,
                    "medianMs": null,
                    "p95Ms": null,
                    "runner": {"platform": "linux", "arch": "x64", "node": "v24"}
                },
                "stopReason": "complete"
            },
            "findings": {"introduced": 0, "existing": 0, "repeated": 0, "fixable": 0, "resolved": 0},
            "samples": [{
                "state": "evaluated",
                "sample": {
                    "id": head,
                    "unit": {"kind": "commit", "head": head},
                    "state": "ready",
                    "revisions": {"base": base, "head": head}
                },
                "decisions": [{
                    "policy": {"id": "observe", "mode": "observe"},
                    "decision": {
                        "schemaVersion": "offing.ci-decision.v1",
                        "policy": {"id": "observe", "mode": "observe"},
                        "status": "report-only",
                        "exitCode": 0,
                        "reason": "observe-policy",
                        "findings": {"introduced": [], "existing": [], "resolved": []}
                    }
                }]
            }],
            "suggestion": {"mode": "observe", "reason": "The sample did not demonstrate a Protect block."}
        })
    }

    #[test]
    fn validates_with_the_packaged_schema() {
        let valid = valid_report("0.1.9", None, None);
        assert!(parse_replay(&valid).unwrap().is_some());
        let mut invalid = valid.clone();
        invalid["unexpected"] = json!(true);
        assert!(parse_replay(&invalid).unwrap().is_none());
        let mut bad_decision = valid.clone();
        bad_decision["samples"][0]["decisions"][0]["decision"]["exitCode"] = json!(9);
        assert!(parse_replay(&bad_decision).unwrap().is_none());
        let mut incomplete_decision = valid.clone();
        incomplete_decision["samples"][0]["decisions"][0]["decision"] =
            json!({"policy": {"id": "observe", "mode": "observe"}, "status": "policy-fail"});
        assert!(parse_replay(&incomplete_decision).unwrap().is_none());
        assert!(
            parse_replay(&json!({"schemaVersion": "x"}))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn compares_saved_reports_without_network() {
        let root = NodeFileSystem
            .make_temporary_directory("offing-replay-report-test-")
            .unwrap();
        let save = |name: &str, value: &Value| {
            let path = format!("{root}/{name}");
            fs::write(&path, serde_json::to_string(value).unwrap()).unwrap();
            path
        };
        let current = valid_report("0.1.9", Some("base"), Some("policy"));
        let same = compare_saved_replay(&current, &save("same.json", &current)).unwrap();
        assert_eq!(same["comparable"], json!(true));
        assert_eq!(same["before"], current["replayBenchmark"]["counts"]);

        let bad_path = format!("{root}/bad.json");
        fs::write(&bad_path, "{").unwrap();
        assert_eq!(
            compare_saved_replay(&current, &bad_path).unwrap()["reason"],
            json!("The comparison report could not be read as JSON.")
        );
        let schema_path = save("schema.json", &json!({"schemaVersion": "x"}));
        assert_eq!(
            compare_saved_replay(&current, &schema_path).unwrap()["reason"],
            json!("The comparison report does not match the replay v1 schema.")
        );

        let engine_only = valid_report("0.2.0", Some("base"), Some("policy"));
        let comparable =
            compare_saved_replay(&engine_only, &save("engine.json", &current)).unwrap();
        assert_eq!(comparable["comparable"], json!(true));

        let engine_and_base = valid_report("0.2.0", Some("other"), Some("policy"));
        assert_eq!(
            compare_saved_replay(&engine_and_base, &save("engine-base.json", &current)).unwrap()["reason"],
            json!("Multiple comparison inputs changed: isolate engine, baseline or policy.")
        );

        let other_time = {
            let mut value = current.clone();
            value["replayBenchmark"]["provenance"]["evaluatedAt"] = json!("2026-12-29T00:00:00Z");
            value
        };
        assert_eq!(
            compare_saved_replay(&other_time, &save("time.json", &current)).unwrap()["reason"],
            json!("Evaluation time, Ebb data or scan configuration differs.")
        );

        let other_selection = {
            let mut value = current.clone();
            value["replayBenchmark"]["provenance"]["selection"]["last"] = json!(4);
            value
        };
        assert_eq!(
            compare_saved_replay(&other_selection, &save("selection.json", &current)).unwrap()["reason"],
            json!("The selected history, immutable ranges or evaluated coverage differs.")
        );
        let _ = fs::remove_dir_all(&root);
    }
}
