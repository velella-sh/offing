//! Port of `src/github-action/autopilot-evidence.ts`.

use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::port::agent_drivers::result::{checked_result, read_json_file};
use crate::port::autopilot::limits::secrets::ChildEnvironments;
use crate::port::offing_error::{js_join, js_number_to_string, js_number_value};
use crate::port::proof::document::{
    MAX_PROOF_BYTES, checked_test_run, checked_verify_result, digest,
};
use crate::port::proof::publish::prepare_autopilot_proof_publication;
use crate::port::required::{CoreResult, JsError, js_trim};
use crate::port::version::VERSION;

const CAPTURE_BUDGET: usize = 16 * 1024 * 1024;

fn port_error(error: crate::port::offing_error::PortError) -> JsError {
    let converted = JsError::new(&error.name, error.message);
    match error.code {
        Some(code) => converted.with_code(code),
        None => converted,
    }
}

/// The deferred `src/fix/git.ts` git invocation.
pub trait GitCommand: Send + Sync {
    fn git(&self, root: &str, args: &[String]) -> CoreResult<String>;
}

pub struct DeferredGitCommand;

impl GitCommand for DeferredGitCommand {
    fn git(&self, _root: &str, _args: &[String]) -> CoreResult<String> {
        Err(JsError::error(
            "deferred: src/fix/git.ts git is not wired yet",
        ))
    }
}

pub struct AutopilotEvidence {
    source: Value,
    initial_secrets: Vec<String>,
    names: Vec<String>,
    environments: ChildEnvironments,
    logs: HashMap<String, String>,
    bytes: usize,
}

impl AutopilotEvidence {
    pub fn configure(&mut self, secret_env: &[String]) {
        let mut names = self.initial_secrets.clone();
        for name in secret_env {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
        self.names = names;
        self.environments = crate::port::autopilot::limits::secrets::child_environments(
            &self.source,
            "replay",
            &self.names,
        );
    }

    pub fn capture(&mut self, raw: &str) -> CoreResult<String> {
        let safe = self.environments.redact(raw);
        let sha = digest(&safe);
        if !self.logs.contains_key(&sha) {
            self.bytes += safe.len();
            if self.bytes > CAPTURE_BUDGET {
                return Err(JsError::error(
                    "Autopilot test logs exceed the proof capture budget.",
                ));
            }
            self.logs.insert(sha, safe.clone());
        }
        Ok(safe)
    }

    pub fn publish(&self, root: &str, directory: &str, run: &Value) -> CoreResult<Value> {
        terminal_proof(root, directory, run, &self.logs, &self.source, &self.names)
    }

    pub fn publish_with(
        &self,
        root: &str,
        directory: &str,
        run: &Value,
        git: &dyn GitCommand,
    ) -> CoreResult<Value> {
        terminal_proof_with(
            root,
            directory,
            run,
            &self.logs,
            &self.source,
            &self.names,
            git,
        )
    }
}

/// ```typescript
/// autopilotEvidence(source: NodeJS.ProcessEnv, initialSecrets: readonly string[])
/// ```
pub fn autopilot_evidence(source: &Value, initial_secrets: &[String]) -> AutopilotEvidence {
    let environments = crate::port::autopilot::limits::secrets::child_environments(
        source,
        "replay",
        initial_secrets,
    );
    AutopilotEvidence {
        source: source.clone(),
        initial_secrets: initial_secrets.to_vec(),
        names: initial_secrets.to_vec(),
        environments,
        logs: HashMap::new(),
        bytes: 0,
    }
}

/// ```typescript
/// testEvidence(read: (name: string) => Promise<unknown>, verify: Proof["verify"], turn: number)
/// ```
pub fn test_evidence(
    read: &dyn Fn(&str) -> CoreResult<Value>,
    verify: &Value,
    turn: f64,
) -> CoreResult<Value> {
    let tests = if turn > 0.0 {
        read(&format!("turn-{}-tests.json", js_number_to_string(turn)))?
    } else {
        match read("codemods-tests.json") {
            Ok(value) if !value.is_null() => value,
            _ => read("baseline-tests.json")?,
        }
    };
    let tests = tests
        .as_array()
        .ok_or_else(|| JsError::error("Autopilot did not record test evidence."))?;
    let mut test_runs = Vec::with_capacity(tests.len());
    for test in tests {
        test_runs.push(checked_test_run(test)?);
    }
    let mut linked: HashSet<i64> = HashSet::new();
    let mut command_results = Vec::new();
    let commands = verify
        .get("commands")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (command_index, command) in commands.iter().enumerate() {
        let expected = command.get("command").and_then(Value::as_str);
        let mut found: i64 = -1;
        for (run_index, run) in test_runs.iter().enumerate() {
            if linked.contains(&(run_index as i64)) {
                continue;
            }
            let run_command = run
                .get("command")
                .map(|value| serde_json::to_string(value).unwrap_or_default());
            if run_command.as_deref() == expected {
                found = run_index as i64;
                break;
            }
        }
        linked.insert(found);
        command_results.push(json!({
            "commandIndex": command_index as i64,
            "testRunIndex": found,
        }));
    }
    Ok(json!({
        "testRuns": test_runs,
        "commandResults": command_results,
    }))
}

fn read_evidence_file(directory: &str, name: &str) -> CoreResult<Value> {
    let path = js_join(&[directory, name]);
    read_json_file(&path, MAX_PROOF_BYTES as f64).map_err(port_error)
}

/// ```typescript
/// terminalProof(root: string, directory: string, run: AutopilotRun, logs: ReadonlyMap<string, string>, source: NodeJS.ProcessEnv, names: readonly string[])
/// ```
pub fn terminal_proof(
    root: &str,
    directory: &str,
    run: &Value,
    logs: &HashMap<String, String>,
    source: &Value,
    names: &[String],
) -> CoreResult<Value> {
    terminal_proof_with(
        root,
        directory,
        run,
        logs,
        source,
        names,
        &DeferredGitCommand,
    )
}

pub fn terminal_proof_with(
    root: &str,
    directory: &str,
    run: &Value,
    logs: &HashMap<String, String>,
    source: &Value,
    names: &[String],
    git: &dyn GitCommand,
) -> CoreResult<Value> {
    let progress = run
        .get("replay")
        .filter(|value| crate::port::offing_error::js_truthy(value))
        .and_then(Value::as_object)
        .ok_or_else(|| JsError::error("Autopilot did not record a terminal verification."))?;
    let read = |name: &str| read_evidence_file(directory, name);
    let verify = checked_verify_result(&read("final-verify-result.json")?)?;
    let attempts = run
        .get("transitions")
        .and_then(Value::as_array)
        .map(|transitions| {
            transitions
                .iter()
                .filter(|phase| phase.as_str() == Some("agent-turn"))
                .count()
        })
        .unwrap_or(0);
    let mut agent_runs = Vec::with_capacity(attempts);
    for index in 0..attempts {
        let name = format!("turn-{}-agent.json", index + 1);
        agent_runs.push(checked_result(&read(&name)?).map_err(port_error)?);
    }
    let turn = progress
        .get("turn")
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN);
    let tests = test_evidence(&read, &verify, turn)?;
    let git_version = git.git(root, &["--version".to_string()])?;
    let tools = json!({
        "offing": VERSION,
        "git": js_trim(&git_version),
    });
    let elapsed_ms = progress.get("elapsedMs").cloned().unwrap_or(Value::Null);
    let cost_cents = progress
        .get("usage")
        .and_then(|usage| usage.get("costCents"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let budget = json!({
        "elapsedMs": elapsed_ms,
        "costUsd": js_number_value(cost_cents / 100.0),
    });
    let evidence = json!({
        "repo": root,
        "verify": verify,
        "agentRuns": agent_runs,
        "tools": tools,
        "budget": budget,
        "testRuns": tests.get("testRuns").cloned().unwrap_or_else(|| json!([])),
        "commandResults": tests.get("commandResults").cloned().unwrap_or_else(|| json!([])),
    });
    prepare_autopilot_proof_publication(run, &evidence, logs, source, names)
}

fn temporary_directory(prefix: &str, parent: &Path) -> CoreResult<PathBuf> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    loop {
        let count = COUNTER.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let seed = (nanos as u64)
            .wrapping_add((std::process::id() as u64) << 32)
            .wrapping_add(count);
        let mut suffix = String::with_capacity(6);
        let mut value = seed;
        for _ in 0..6 {
            suffix.push(alphabet[(value % alphabet.len() as u64) as usize] as char);
            value = value / alphabet.len() as u64 + 7;
        }
        let path = parent.join(format!("{prefix}{suffix}"));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(JsError::error(error.to_string())),
        }
    }
}

/// ```typescript
/// writeAutopilotArtifact(files: ReadonlyMap<string, string>, temporary?: string)
/// ```
pub fn write_autopilot_artifact(
    files: &Map<String, Value>,
    temporary: Option<&str>,
) -> CoreResult<String> {
    let parent = temporary
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let directory = temporary_directory("offing-action-proof-", &parent)?;
    for (name, value) in files {
        let Some(bytes) = value.as_str() else {
            return Err(JsError::type_error(
                "Autopilot artifact contents must be text.",
            ));
        };
        let path = directory.join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&path)
            .map_err(|error| JsError::error(error.to_string()))?;
        file.write_all(bytes.as_bytes())
            .map_err(|error| JsError::error(error.to_string()))?;
    }
    Ok(directory.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockGit {
        version: String,
        calls: AtomicUsize,
    }

    impl GitCommand for MockGit {
        fn git(&self, _root: &str, args: &[String]) -> CoreResult<String> {
            assert_eq!(args, &["--version".to_string()]);
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.version.clone())
        }
    }

    fn temp_dir(prefix: &str) -> String {
        let path = temporary_directory(prefix, &std::env::temp_dir()).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn cleanup(path: &str) {
        let _ = std::fs::remove_dir_all(path);
    }

    #[test]
    fn evidence_redacts_and_reconfigures_captured_logs() {
        let marked = "value-from-parent-env";
        let shaped = format!("ghp_{}", "x".repeat(36));
        let source = json!({
            "PRIVATE_ENV": marked,
            "ABC_SECRET": "another-secret",
        });
        let mut evidence = autopilot_evidence(&source, &["PRIVATE_ENV".into()]);
        assert_eq!(
            evidence.capture(&format!("{marked} {shaped}")).unwrap(),
            "[REDACTED] [REDACTED]"
        );
        evidence.configure(&["ABC_SECRET".into()]);
        assert_eq!(evidence.capture("another-secret").unwrap(), "[REDACTED]");
        assert_eq!(
            evidence
                .capture(&format!("{marked} another-secret"))
                .unwrap(),
            "[REDACTED] [REDACTED]"
        );
        assert_eq!(evidence.capture(marked).unwrap(), "[REDACTED]");
        assert_eq!(evidence.logs.len(), 2);
    }

    #[test]
    fn capture_rejects_logs_over_the_budget() {
        let mut evidence = autopilot_evidence(&json!({}), &[]);
        assert_eq!(evidence.capture("first").unwrap(), "first");
        evidence.bytes = CAPTURE_BUDGET;
        let error = evidence.capture("y").unwrap_err();
        assert_eq!(
            error.message,
            "Autopilot test logs exceed the proof capture budget."
        );
    }

    #[test]
    fn test_evidence_links_each_verification_command_once() {
        let run = json!({
            "schemaVersion": "offing.test-run.v1",
            "command": ["node", "tests/a.js"],
            "attempts": [{
                "exitCode": 0,
                "durationMs": 1,
                "status": "passed",
                "totals": null,
                "failures": [],
                "logs": {
                    "stdout": {"sha256": "a".repeat(64), "tail": ""},
                    "stderr": {"sha256": "b".repeat(64), "tail": ""}
                }
            }],
            "flaky": []
        });
        let verify = json!({
            "commands": [
                {"command": "[\"node\",\"tests/a.js\"]"},
                {"command": "[\"node\",\"tests/a.js\"]"}
            ]
        });
        let read = |name: &str| -> CoreResult<Value> {
            match name {
                "turn-2-tests.json" => Ok(json!([run.clone()])),
                _ => Err(JsError::error(format!("missing {name}"))),
            }
        };
        let evidence = test_evidence(&read, &verify, 2.0).unwrap();
        assert_eq!(evidence["testRuns"].as_array().unwrap().len(), 1);
        assert_eq!(
            evidence["commandResults"],
            json!([
                {"commandIndex": 0, "testRunIndex": 0},
                {"commandIndex": 1, "testRunIndex": -1}
            ])
        );
        let fallback = |name: &str| -> CoreResult<Value> {
            match name {
                "codemods-tests.json" => Err(JsError::error("missing")),
                "baseline-tests.json" => Ok(json!([])),
                _ => Err(JsError::error("unexpected")),
            }
        };
        assert_eq!(
            test_evidence(&fallback, &json!({"commands": []}), 0.0).unwrap(),
            json!({"testRuns": [], "commandResults": []})
        );
        let missing = |_name: &str| -> CoreResult<Value> { Ok(json!(null)) };
        let error = test_evidence(&missing, &verify, 0.0).unwrap_err();
        assert_eq!(error.message, "Autopilot did not record test evidence.");
    }

    #[test]
    fn write_artifact_creates_private_files_in_a_new_directory() {
        let root = temp_dir("offing-artifact-test-");
        let mut files = Map::new();
        files.insert("a.txt".into(), Value::String("alpha\n".into()));
        files.insert("b.txt".into(), Value::String("beta".into()));
        let directory = write_autopilot_artifact(&files, Some(&root)).unwrap();
        assert!(Path::new(&directory).starts_with(&root));
        assert_eq!(
            std::fs::read_to_string(format!("{directory}/a.txt")).unwrap(),
            "alpha\n"
        );
        assert_eq!(
            std::fs::read_to_string(format!("{directory}/b.txt")).unwrap(),
            "beta"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(format!("{directory}/a.txt"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        // Calling again uses a different temporary directory.
        let second = write_autopilot_artifact(&files, Some(&root)).unwrap();
        assert_ne!(directory, second);
        cleanup(&root);
    }

    #[test]
    fn terminal_proof_reads_recorded_turn_evidence_and_trims_git_version() {
        let repo = temp_dir("offing-evidence-repo-");
        let directory = temp_dir("offing-evidence-dir-");
        let run_git = |args: &[&str]| {
            let output = std::process::Command::new("git")
                .current_dir(&repo)
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?}: {:?}", output);
            String::from_utf8_lossy(&output.stdout).trim().to_owned()
        };
        run_git(&["init", "-q"]);
        std::fs::write(format!("{repo}/a.txt"), "one\n").unwrap();
        run_git(&["add", "."]);
        run_git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            "one",
        ]);
        let base = run_git(&["rev-parse", "HEAD"]);
        std::fs::write(format!("{repo}/a.txt"), "two\n").unwrap();
        run_git(&["add", "."]);
        run_git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            "two",
        ]);
        let head = run_git(&["rev-parse", "HEAD"]);
        let verify = json!({
            "schemaVersion": "offing.verify-result.v1",
            "before": {"commit": base, "offingVersion": "0.1.9", "ebbDataVersion": "x"},
            "after": {"commit": head, "offingVersion": "0.1.9", "ebbDataVersion": "x"},
            "counts": {"resolved": 0, "remaining": 0, "introduced": 0},
            "resolved": [],
            "remaining": [],
            "introduced": [],
            "verdict": "passed",
            "commands": []
        });
        std::fs::write(
            format!("{directory}/final-verify-result.json"),
            serde_json::to_string(&verify).unwrap(),
        )
        .unwrap();
        std::fs::write(format!("{directory}/baseline-tests.json"), "[]").unwrap();
        let run = json!({
            "schemaVersion": "offing.autopilot-run.v1",
            "mode": "prepare",
            "state": "stopped",
            "stopReason": "recording-exhausted",
            "transitions": ["scan", "plan", "stopped"],
            "checkout": {"id": "Abc123", "branch": "offing/autopilot/Abc123", "baseCommit": base},
            "replay": {
                "head": base,
                "context": "a".repeat(64),
                "usage": {"turns": 0, "tokens": 0, "costCents": 0},
                "elapsedMs": 30,
                "tests": "unavailable",
                "turn": 0,
                "resume": 0
            }
        });
        let git = MockGit {
            version: "git version 2.43.0\n".into(),
            calls: AtomicUsize::new(0),
        };
        let evidence = autopilot_evidence(&json!({}), &[]);
        let published = evidence
            .publish_with(&repo, &directory, &run, &git)
            .unwrap();
        assert_eq!(git.calls.load(Ordering::SeqCst), 1);
        let files = published.get("files").and_then(Value::as_object).unwrap();
        let proof_text = files.get("offing-proof.json").unwrap().as_str().unwrap();
        let proof: Value = serde_json::from_str(proof_text).unwrap();
        assert_eq!(proof["tools"]["git"], "git version 2.43.0");
        assert_eq!(proof["tools"]["offing"], VERSION);
        assert_eq!(proof["budget"]["elapsedMs"], 30);
        assert_eq!(proof["budget"]["costUsd"].as_f64(), Some(0.0));
        assert!(!proof_text.contains("git version 2.43.0\n"));
        cleanup(&repo);
        cleanup(&directory);
    }

    #[test]
    fn terminal_proof_requires_a_replay_checkpoint() {
        let error = terminal_proof(
            "/repo",
            "/dir",
            &json!({"transitions": []}),
            &HashMap::new(),
            &json!({}),
            &[],
        )
        .unwrap_err();
        assert_eq!(
            error.message,
            "Autopilot did not record a terminal verification."
        );
    }
}
