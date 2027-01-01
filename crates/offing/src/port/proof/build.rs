//! Port of `src/proof/build.ts`.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::port::autopilot::state::{advance_run, start_run};
use crate::port::proof::check::read_proof_range;
use crate::port::proof::document::{
    MAX_LOG_BYTES, checked_autopilot_run, checked_proof, checked_verify_result, digest, invalid,
};
use crate::port::required::CoreResult;
use crate::port::verify_result::is_git_commit;

struct RecordedRange {
    run: Value,
    outcome: String,
    range: Value,
}

fn recorded_range(input: &Value, verify: &Value) -> CoreResult<RecordedRange> {
    let run = checked_autopilot_run(input)?;
    let state = run
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if state != "done" && state != "stopped" {
        return Err(invalid("Expected a terminal Autopilot run."));
    }
    if run.get("mode").and_then(Value::as_str) == Some("dry-run") {
        return Err(invalid(
            "A dry run cannot provide checkout or execution evidence.",
        ));
    }
    let transitions = run
        .get("transitions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if transitions.len() > 10_000 {
        return Err(invalid("Autopilot run exceeds the transition limit."));
    }
    let mut replay = start_run(run.get("mode").unwrap_or(&Value::Null))?;
    for phase in transitions.iter().skip(1) {
        let next = if phase.as_str() == Some("stopped") {
            serde_json::json!({
                "stop": run.get("stopReason").and_then(Value::as_str).unwrap_or("stopped")
            })
        } else {
            phase.clone()
        };
        advance_run(&mut replay, &next)
            .map_err(|_| invalid("Autopilot run has an invalid transition sequence."))?;
    }
    if replay.get("state").and_then(Value::as_str) != Some(state.as_str()) {
        return Err(invalid(
            "Autopilot run state disagrees with its transitions.",
        ));
    }
    if let Some(checkout) = run.get("checkout")
        && checkout.as_object().is_some()
    {
        let id = checkout.get("id").and_then(Value::as_str).unwrap_or("");
        let branch = checkout.get("branch").and_then(Value::as_str).unwrap_or("");
        if branch != format!("offing/autopilot/{id}") {
            return Err(invalid("Autopilot checkout ID and branch do not match."));
        }
    }
    let base = run
        .get("checkout")
        .and_then(|checkout| checkout.get("baseCommit"))
        .cloned()
        .unwrap_or(Value::Null);
    let head = verify
        .get("after")
        .and_then(|after| after.get("commit"))
        .cloned()
        .unwrap_or(Value::Null);
    let before_commit = verify
        .get("before")
        .and_then(|before| before.get("commit"))
        .cloned()
        .unwrap_or(Value::Null);
    if !is_git_commit(&base)? || !is_git_commit(&head)? || base != before_commit {
        return Err(invalid(
            "Autopilot checkout and verification scans must identify the same commit range.",
        ));
    }
    Ok(RecordedRange {
        run,
        outcome: state.to_owned(),
        range: serde_json::json!({"base": base, "head": head}),
    })
}

fn match_command(command: &str, argv: &[String]) -> bool {
    let serialized =
        serde_json::to_string(&argv.iter().cloned().map(Value::String).collect::<Vec<_>>())
            .unwrap_or_default();
    if command == serialized {
        return true;
    }
    let allowed = argv.iter().all(|arg| {
        arg.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(
                    character,
                    '_' | '.' | '/' | ':' | '@' | '%' | '+' | '=' | ',' | '-'
                )
        })
    });
    allowed && command == argv.join(" ")
}

struct LogCollector {
    logs: HashMap<String, String>,
    total: usize,
}

impl LogCollector {
    fn new(proof: &Value, source: &HashMap<String, String>) -> CoreResult<Self> {
        let mut collector = Self {
            logs: HashMap::new(),
            total: 0,
        };
        if let Some(runs) = proof.get("testRuns").and_then(Value::as_array) {
            for run in runs {
                if let Some(attempts) = run.get("attempts").and_then(Value::as_array) {
                    for attempt in attempts {
                        if let Some(logs) = attempt.get("logs").and_then(Value::as_object) {
                            for stream in ["stdout", "stderr"] {
                                let sha = logs
                                    .get(stream)
                                    .and_then(|log| log.get("sha256"))
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_owned();
                                collector.add(&sha, source.get(&sha))?;
                            }
                        }
                    }
                }
            }
        }
        Ok(collector)
    }

    fn add(&mut self, sha256: &str, text: Option<&String>) -> CoreResult<()> {
        if self.logs.contains_key(sha256) {
            return Ok(());
        }
        let Some(text) = text else {
            return Err(invalid("Test run source log is missing or inconsistent."));
        };
        let size = text.len();
        self.total += size;
        if size > MAX_LOG_BYTES || self.total > MAX_LOG_BYTES * 2 {
            return Err(invalid("Autopilot proof exceeds the source log limits."));
        }
        if digest(text) != sha256 {
            return Err(invalid("Test run source log is missing or inconsistent."));
        }
        self.logs.insert(sha256.to_owned(), text.clone());
        Ok(())
    }
}

fn apply_execution(
    command: &mut Value,
    test_run: Option<&Value>,
    source: &mut LogCollector,
) -> CoreResult<()> {
    let attempt = test_run
        .and_then(|run| run.get("attempts"))
        .and_then(Value::as_array)
        .and_then(|attempts| attempts.last());
    let Some(test_run) = test_run else {
        return Err(invalid(
            "Verification command does not match the linked test run argv.",
        ));
    };
    let Some(attempt) = attempt else {
        return Err(invalid(
            "Verification command does not match the linked test run argv.",
        ));
    };
    let argv: Vec<String> = test_run
        .get("command")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let command_text = command.get("command").and_then(Value::as_str).unwrap_or("");
    if !match_command(command_text, &argv) {
        return Err(invalid(
            "Verification command does not match the linked test run argv.",
        ));
    }
    let status = attempt.get("status").and_then(Value::as_str).unwrap_or("");
    let exit_code = attempt.get("exitCode");
    if status == "timed-out" && exit_code.is_some_and(|value| !value.is_null()) {
        return Err(invalid("A timed-out test run cannot have an exit code."));
    }
    let failed_tests = attempt
        .get("totals")
        .and_then(|totals| totals.get("failed"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        > 0.0;
    let exit_zero = exit_code.and_then(Value::as_f64) == Some(0.0);
    if status == "passed" && (!exit_zero || failed_tests) {
        return Err(invalid(
            "A passing test run must have a zero exit code and no reported failures.",
        ));
    }
    if status == "failed" && exit_zero && !failed_tests {
        return Err(invalid(
            "A failed test run with a zero exit code must report failing tests.",
        ));
    }
    let stdout = attempt
        .get("logs")
        .and_then(|logs| logs.get("stdout"))
        .and_then(|log| log.get("sha256"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let stderr = attempt
        .get("logs")
        .and_then(|logs| logs.get("stderr"))
        .and_then(|log| log.get("sha256"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let stdout_log = source.logs.get(stdout).cloned().unwrap_or_default();
    let stderr_log = source.logs.get(stderr).cloned().unwrap_or_default();
    let combined = format!("[stdout]\n{stdout_log}\n[stderr]\n{stderr_log}");
    let sha256 = digest(&combined);
    source.add(&sha256, Some(&combined))?;
    if let Some(object) = command.as_object_mut() {
        object.insert(
            "status".into(),
            Value::String(
                if status == "passed" {
                    "passed"
                } else {
                    "failed"
                }
                .into(),
            ),
        );
        object.insert("exitCode".into(), exit_code.cloned().unwrap_or(Value::Null));
        object.insert("logSha256".into(), Value::String(sha256));
    }
    Ok(())
}

struct CommandLink {
    command_index: i64,
    test_run_index: Option<i64>,
}

fn command_link(input: &Value) -> CoreResult<CommandLink> {
    let Some(object) = input.as_object() else {
        return Err(invalid("Invalid verification command link."));
    };
    if !object.contains_key("commandIndex") || !object.contains_key("testRunIndex") {
        return Err(invalid("Invalid verification command link."));
    }
    let command_index_value = object.get("commandIndex").unwrap_or(&Value::Null);
    let Some(command_index) = command_index_value
        .as_f64()
        .filter(|value| value.is_finite() && value.fract() == 0.0)
    else {
        return Err(invalid("Expected an integer verification command index."));
    };
    let test_run_index_value = object.get("testRunIndex").unwrap_or(&Value::Null);
    let test_run_index = if test_run_index_value.is_null() {
        None
    } else {
        let Some(index) = test_run_index_value
            .as_f64()
            .filter(|value| value.is_finite() && value.fract() == 0.0)
        else {
            return Err(invalid("Expected an integer test run index or a skip."));
        };
        Some(index as i64)
    };
    Ok(CommandLink {
        command_index: command_index as i64,
        test_run_index,
    })
}

fn verification_evidence(
    proof: &mut Value,
    bindings: Option<&Value>,
    source: &mut LogCollector,
) -> CoreResult<()> {
    let test_runs: Vec<Value> = proof
        .get("testRuns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let commands_len = proof
        .get("verify")
        .and_then(|verify| verify.get("commands"))
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    {
        let commands = proof
            .get_mut("verify")
            .and_then(|verify| verify.get_mut("commands"))
            .and_then(Value::as_array_mut)
            .ok_or_else(|| invalid("Expected verification commands."))?;
        for command in commands.iter_mut() {
            if let Some(object) = command.as_object_mut() {
                object.insert("status".into(), Value::String("not-run".into()));
                object.insert("exitCode".into(), Value::Null);
                object.insert("logSha256".into(), Value::Null);
            }
        }
    }
    let Some(bindings) = bindings.and_then(Value::as_array) else {
        return Err(invalid("Invalid verification command links."));
    };
    if bindings.len() > commands_len {
        return Err(invalid("Invalid verification command links."));
    }
    let mut linked = HashSet::new();
    for binding in bindings {
        let link = command_link(binding)?;
        if link.command_index < 0 || link.command_index as usize >= commands_len {
            return Err(invalid("Invalid or repeated verification command link."));
        }
        if !linked.insert(link.command_index) {
            return Err(invalid("Invalid or repeated verification command link."));
        }
        let test_run_index = match link.test_run_index {
            None => {
                let commands = proof
                    .get_mut("verify")
                    .and_then(|verify| verify.get_mut("commands"))
                    .and_then(Value::as_array_mut)
                    .unwrap();
                if let Some(command) = commands.get_mut(link.command_index as usize)
                    && let Some(object) = command.as_object_mut()
                {
                    object.insert("status".into(), Value::String("skipped".into()));
                }
                continue;
            }
            Some(index) if index < 0 => {
                return Err(invalid(
                    "Verification command does not match the linked test run argv.",
                ));
            }
            Some(index) => index as usize,
        };
        let test_run = test_runs.get(test_run_index);
        let commands = proof
            .get_mut("verify")
            .and_then(|verify| verify.get_mut("commands"))
            .and_then(Value::as_array_mut)
            .unwrap();
        let command = commands
            .get_mut(link.command_index as usize)
            .ok_or_else(|| invalid("Invalid or repeated verification command link."))?;
        apply_execution(command, test_run, source)?;
    }
    let remaining = proof
        .get("verify")
        .and_then(|verify| verify.get("counts"))
        .and_then(|counts| counts.get("remaining"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let introduced = proof
        .get("verify")
        .and_then(|verify| verify.get("counts"))
        .and_then(|counts| counts.get("introduced"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let command_failed = proof
        .get("verify")
        .and_then(|verify| verify.get("commands"))
        .and_then(Value::as_array)
        .is_some_and(|commands| {
            commands
                .iter()
                .any(|command| command.get("status").and_then(Value::as_str) == Some("failed"))
        });
    let verdict = if remaining != 0.0 || introduced != 0.0 || command_failed {
        "failed"
    } else {
        "passed"
    };
    if let Some(verify) = proof.get_mut("verify").and_then(Value::as_object_mut) {
        verify.insert("verdict".into(), Value::String(verdict.into()));
    }
    Ok(())
}

/// ```typescript
/// buildAutopilotProof(input, evidence, logs): Promise<{ proof, logs }>
/// ```
pub fn build_autopilot_proof(
    input: &Value,
    evidence: &Value,
    logs: &HashMap<String, String>,
) -> CoreResult<Value> {
    let repo = evidence.get("repo").and_then(Value::as_str).unwrap_or("");
    if repo.is_empty() {
        return Err(invalid(
            "Expected a local repository for the Autopilot proof.",
        ));
    }
    let verify = checked_verify_result(evidence.get("verify").unwrap_or(&Value::Null))?;
    let recorded = recorded_range(input, &verify)?;
    let diff = read_proof_range(repo, &recorded.range)?;
    let mut proof = checked_proof(&serde_json::json!({
        "schemaVersion": "offing.proof.v1",
        "outcome": recorded.outcome,
        "range": recorded.range,
        "verify": verify,
        "testRuns": evidence.get("testRuns").cloned().unwrap_or(Value::Null),
        "agentRuns": evidence.get("agentRuns").cloned().unwrap_or(Value::Null),
        "diff": diff,
        "budget": evidence.get("budget").cloned().unwrap_or(Value::Null),
        "tools": evidence.get("tools").cloned().unwrap_or(Value::Null),
    }))?;
    let transitions = recorded
        .run
        .get("transitions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let turns = transitions
        .iter()
        .filter(|phase| phase.as_str() == Some("agent-turn"))
        .count();
    let agent_runs = proof
        .get("agentRuns")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if agent_runs != turns {
        return Err(invalid(
            "Agent results do not match the recorded Autopilot turns.",
        ));
    }
    let test_runs = proof
        .get("testRuns")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if test_runs > 0
        && !transitions
            .iter()
            .any(|phase| matches!(phase.as_str(), Some("baseline-tests" | "tests")))
    {
        return Err(invalid(
            "Test results require a recorded Autopilot test phase.",
        ));
    }
    let mut source = LogCollector::new(&proof, logs)?;
    verification_evidence(&mut proof, evidence.get("commandResults"), &mut source)?;
    if recorded.outcome == "done" {
        let verdict = proof
            .get("verify")
            .and_then(|verify| verify.get("verdict"))
            .and_then(Value::as_str);
        let passed = proof
            .get("verify")
            .and_then(|verify| verify.get("commands"))
            .and_then(Value::as_array)
            .is_some_and(|commands| {
                commands
                    .iter()
                    .any(|command| command.get("status").and_then(Value::as_str) == Some("passed"))
            });
        if verdict == Some("failed") || !passed {
            return Err(invalid(
                "A completed run requires passing verification and a passing recorded test.",
            ));
        }
    }
    let logs_object: serde_json::Map<String, Value> = source
        .logs
        .iter()
        .map(|(key, value)| (key.clone(), Value::String(value.clone())))
        .collect();
    Ok(serde_json::json!({
        "proof": proof,
        "logs": logs_object,
    }))
}
