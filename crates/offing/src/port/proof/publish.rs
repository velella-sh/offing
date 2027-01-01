//! Port of `src/proof/publish.ts`.

use std::collections::HashMap;

use indexmap::IndexMap;
use serde_json::Value;

use crate::port::autopilot::limits::secrets::child_environments;
use crate::port::proof::build::build_autopilot_proof;
use crate::port::proof::document::{
    MAX_LOG_BYTES, MAX_PROOF_BYTES, PROOF_FILE, check_summary, checked_proof, digest, invalid,
    log_evidence, log_name,
};
use crate::port::required::{CoreResult, JsError, js_number};

const MARKER: &str = "<!-- offing-proof:v1 -->";
const INLINE_BYTES: usize = 48 * 1024;

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn render_verification_summary(proof: &Value) -> String {
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut skipped = 0usize;
    let mut not_run = 0usize;
    if let Some(commands) = proof
        .get("verify")
        .and_then(|verify| verify.get("commands"))
        .and_then(Value::as_array)
    {
        for command in commands {
            match command.get("status").and_then(Value::as_str).unwrap_or("") {
                "passed" => passed += 1,
                "failed" => failed += 1,
                "skipped" => skipped += 1,
                _ => not_run += 1,
            }
        }
    }
    format!(
        "- Verification commands — {passed} passed, {failed} failed, {skipped} skipped, {not_run} not run"
    )
}

fn render_summary(proof: &Value, recorded: bool) -> String {
    let agent_runs = proof
        .get("agentRuns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let turns: Vec<Option<f64>> = agent_runs
        .iter()
        .map(|run| run.get("turns").and_then(Value::as_f64))
        .collect();
    let test_runs = proof
        .get("testRuns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let test_statuses: Vec<Option<String>> = test_runs
        .iter()
        .map(|run| {
            run.get("attempts")
                .and_then(Value::as_array)
                .and_then(|attempts| attempts.last())
                .and_then(|attempt| attempt.get("status"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    let passed = test_statuses
        .iter()
        .filter(|status| status.as_deref() == Some("passed"))
        .count();
    let elapsed = proof
        .get("budget")
        .and_then(|budget| budget.get("elapsedMs"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let cost_value = proof
        .get("budget")
        .and_then(|budget| budget.get("costUsd"))
        .cloned()
        .unwrap_or(Value::Null);
    let known_turns: i128 = turns
        .iter()
        .filter_map(|value| *value)
        .map(|value| value as i128)
        .sum();
    let unknown = turns.iter().filter(|value| value.is_none()).count();
    let cost = match cost_value {
        Value::Null => "unreported".to_owned(),
        Value::Number(number) => format!("USD {}", js_number(number.as_f64().unwrap_or(0.0))),
        other => format!("USD {}", other),
    };
    let mut lines = vec![
        "## Offing migration proof".to_owned(),
        String::new(),
        format!(
            "- Outcome — {} (verification {})",
            string_field(proof, "outcome"),
            proof
                .get("verify")
                .map(|verify| string_field(verify, "verdict"))
                .unwrap_or("")
        ),
        format!(
            "- Agent runs — {}, {known_turns} reported turns, {unknown} runs with unreported turns",
            turns.len()
        ),
        format!("- Test runs — {passed} passed of {}", test_statuses.len()),
    ];
    if recorded {
        lines.push(render_verification_summary(proof));
    }
    lines.push(format!("- Budget used — {} ms, {cost}", js_number(elapsed)));
    lines.join("\n")
}

fn render_body(proof: &Value, json: &str, recorded: bool) -> String {
    let fenced = format!("```json\n{json}```\n");
    let evidence = if fenced.len() <= INLINE_BYTES {
        fenced
    } else {
        format!("Artifact: `{PROOF_FILE}` (SHA-256 `{}`).\n", digest(json))
    };
    format!(
        "{}\n\n{MARKER}\n{evidence}",
        render_summary(proof, recorded)
    )
}

fn omit_tails(proof: &mut Value) {
    let Some(test_runs) = proof.get_mut("testRuns").and_then(Value::as_array_mut) else {
        return;
    };
    for run in test_runs {
        let Some(attempts) = run.get_mut("attempts").and_then(Value::as_array_mut) else {
            continue;
        };
        for attempt in attempts {
            if let Some(logs) = attempt.get_mut("logs").and_then(Value::as_object_mut) {
                for stream in ["stdout", "stderr"] {
                    if let Some(log) = logs.get_mut(stream).and_then(Value::as_object_mut) {
                        log.insert("tail".into(), Value::String(String::new()));
                    }
                }
            }
        }
    }
}

fn protect_logs(
    proof: &mut Value,
    source: &HashMap<String, String>,
    redact: &dyn Fn(&str) -> String,
    limit: Option<usize>,
) -> CoreResult<(HashMap<String, String>, IndexMap<String, String>)> {
    let mut protected_digests = HashMap::new();
    let mut files: IndexMap<String, String> = IndexMap::new();
    let mut total_bytes = 0usize;
    omit_tails(proof);
    for (sha256, label) in log_evidence(proof)? {
        if protected_digests.contains_key(&sha256) {
            continue;
        }
        let log = source.get(&sha256);
        let Some(log) = log else {
            return Err(invalid(format!(
                "Expected matching source log evidence for {label}."
            )));
        };
        if log.len() > MAX_LOG_BYTES || digest(log) != sha256 {
            return Err(invalid(format!(
                "Expected matching source log evidence for {label}."
            )));
        }
        let safe = redact(log);
        let size = safe.len();
        if size > MAX_LOG_BYTES {
            return Err(invalid(format!(
                "Redacted log exceeds the limit for {label}."
            )));
        }
        let safe_digest = digest(&safe);
        let name = log_name(&safe_digest);
        if !files.contains_key(&name) {
            total_bytes += size;
        }
        if limit.is_some_and(|limit| total_bytes > limit) {
            return Err(invalid("Redacted proof exceeds the total log limit."));
        }
        protected_digests.insert(sha256, safe_digest);
        files.insert(name, safe);
    }
    Ok((protected_digests, files))
}

fn replace_digests(proof: &mut Value, digests: &HashMap<String, String>) {
    if let Some(commands) = proof
        .get_mut("verify")
        .and_then(|verify| verify.get_mut("commands"))
        .and_then(Value::as_array_mut)
    {
        for command in commands {
            if let Some(sha) = command
                .get("logSha256")
                .and_then(Value::as_str)
                .map(str::to_owned)
                && let Some(replacement) = digests.get(&sha)
                && let Some(object) = command.as_object_mut()
            {
                object.insert("logSha256".into(), Value::String(replacement.clone()));
            }
        }
    }
    if let Some(test_runs) = proof.get_mut("testRuns").and_then(Value::as_array_mut) {
        for run in test_runs {
            let Some(attempts) = run.get_mut("attempts").and_then(Value::as_array_mut) else {
                continue;
            };
            for attempt in attempts {
                if let Some(logs) = attempt.get_mut("logs").and_then(Value::as_object_mut) {
                    for stream in ["stdout", "stderr"] {
                        if let Some(log) = logs.get_mut(stream).and_then(Value::as_object_mut)
                            && let Some(sha) =
                                log.get("sha256").and_then(Value::as_str).map(str::to_owned)
                            && let Some(replacement) = digests.get(&sha)
                        {
                            log.insert("sha256".into(), Value::String(replacement.clone()));
                        }
                    }
                }
            }
        }
    }
}

fn redact_value(value: &Value, redact: &dyn Fn(&str) -> String) -> Value {
    match value {
        Value::String(text) => Value::String(redact(text)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| redact_value(item, redact))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), redact_value(item, redact)))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn escape_json_characters(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, '<' | '>' | '`' | '\u{2028}' | '\u{2029}') {
            out.push_str(&format!("\\u{:04x}", character as u32));
        } else {
            out.push(character);
        }
    }
    out
}

fn publish(
    proof: &Value,
    logs: &HashMap<String, String>,
    source: &Value,
    secret_env: &[String],
    recorded: bool,
) -> CoreResult<Value> {
    let mut checked = checked_proof(proof)?;
    check_summary(&checked)?;
    let environments = child_environments(source, "replay", secret_env);
    let redact = |text: &str| environments.redact(text);
    let limit = recorded.then_some(MAX_LOG_BYTES * 2);
    let (protected_digests, mut files) = protect_logs(&mut checked, logs, &redact, limit)?;
    replace_digests(&mut checked, &protected_digests);
    let redacted_value = redact_value(&checked, &redact);
    let redacted = velella_ebb::validate::js::stringify(&redacted_value, 2);
    let safe_value = velella_ebb::validate::js::parse(&redacted)
        .map_err(|error| JsError::new("SyntaxError", error.message))?;
    let safe = checked_proof(&safe_value)?;
    check_summary(&safe)?;
    let json = format!("{}\n", escape_json_characters(&redacted));
    if json.len() > MAX_PROOF_BYTES {
        return Err(invalid("Redacted proof exceeds the 8 MiB limit."));
    }
    files.insert(PROOF_FILE.to_owned(), json.clone());
    let body = render_body(&safe, &json, recorded);
    let files_value = Value::Object(
        files
            .into_iter()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    );
    Ok(serde_json::json!({
        "body": body,
        "files": files_value,
    }))
}

/// ```typescript
/// prepareProofPublication(proof, logs, source, secretEnv)
/// ```
pub fn prepare_proof_publication(
    proof: &Value,
    logs: &HashMap<String, String>,
    source: &Value,
    secret_env: &[String],
) -> CoreResult<Value> {
    publish(proof, logs, source, secret_env, false)
}

/// ```typescript
/// prepareAutopilotProofPublication(run, evidence, logs, source, secretEnv)
/// ```
pub fn prepare_autopilot_proof_publication(
    run: &Value,
    evidence: &Value,
    logs: &HashMap<String, String>,
    source: &Value,
    secret_env: &[String],
) -> CoreResult<Value> {
    let built = build_autopilot_proof(run, evidence, logs)?;
    let proof = built.get("proof").cloned().unwrap_or(Value::Null);
    let built_logs: HashMap<String, String> = built
        .get("logs")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .filter_map(|(key, value)| {
                    value.as_str().map(|text| (key.clone(), text.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default();
    publish(&proof, &built_logs, source, secret_env, true)
}
