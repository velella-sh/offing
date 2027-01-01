//! Port of `src/policy-replay/history.ts`.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::diff::diff_error;
use crate::port::offing_error::{js_trim, js_trim_end};
use crate::port::policy_replay::contracts::{
    ReplayRevisions, ReplaySample, ReplaySampleReason, ReplaySelection, ReplayUnit,
};
use crate::port::required::CoreResult;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRequest {
    pub program: String,
    pub args: Vec<String>,
    pub root: String,
    pub env: Vec<(String, String)>,
    pub max_buffer: Option<usize>,
    pub timeout_ms: Option<u64>,
}

impl CommandRequest {
    pub fn new(program: &str, args: &[String], root: &str) -> Self {
        Self {
            program: program.to_owned(),
            args: args.to_vec(),
            root: root.to_owned(),
            env: Vec::new(),
            max_buffer: None,
            timeout_ms: None,
        }
    }

    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_owned(), value.to_owned()));
        self
    }

    pub fn max_buffer(mut self, limit: usize) -> Self {
        self.max_buffer = Some(limit);
        self
    }

    pub fn timeout_ms(mut self, milliseconds: u64) -> Self {
        self.timeout_ms = Some(milliseconds);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandError {
    pub message: String,
    pub stderr: Option<String>,
}

impl CommandError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            stderr: None,
        }
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for CommandError {}

/// The external-process seam used by replay history and provider acquisition.
pub trait CommandRunner: Send + Sync {
    fn run(&self, request: &CommandRequest) -> Result<CommandOutput, CommandError>;
}

pub struct ProcessRunner;

fn read_pipe(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

impl CommandRunner for ProcessRunner {
    fn run(&self, request: &CommandRequest) -> Result<CommandOutput, CommandError> {
        let mut command = Command::new(&request.program);
        command
            .args(&request.args)
            .current_dir(&request.root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (key, value) in &request.env {
            command.env(key, value);
        }
        let mut child = command.spawn().map_err(|error| {
            CommandError::new(format!("spawn {} failed: {error}", request.program))
        })?;
        let stdout = child.stdout.take().map(read_pipe);
        let stderr = child.stderr.take().map(read_pipe);
        let timeout = request.timeout_ms.map(Duration::from_millis);
        let started = Instant::now();
        let mut timed_out = false;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Ok(Some(status)),
                Ok(None) => {
                    if timeout.is_some_and(|limit| started.elapsed() >= limit) {
                        timed_out = true;
                        let _ = child.kill();
                        let _ = child.wait();
                        break Ok(None);
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(error);
                }
            }
        };
        let stdout_bytes = stdout
            .and_then(|handle| handle.join().ok())
            .unwrap_or_default();
        let stderr_bytes = stderr
            .and_then(|handle| handle.join().ok())
            .unwrap_or_default();
        if timed_out {
            return Err(CommandError::new(
                "The operation was aborted due to timeout",
            ));
        }
        let status = status.map_err(|error| CommandError::new(error.to_string()))?;
        let Some(status) = status else {
            return Err(CommandError::new(
                "The operation was aborted due to timeout",
            ));
        };
        if !status.success() {
            let stderr_text = String::from_utf8_lossy(&stderr_bytes).into_owned();
            let trimmed = stderr_text.trim();
            let joined_args = request.args.join(" ");
            let message = if trimmed.is_empty() {
                format!("Command failed: {} {joined_args}", request.program)
            } else {
                format!(
                    "Command failed: {} {joined_args}\n{}",
                    request.program, trimmed
                )
            };
            return Err(CommandError {
                message,
                stderr: (!trimmed.is_empty()).then(|| trimmed.to_owned()),
            });
        }
        if let Some(limit) = request.max_buffer
            && stdout_bytes.len() > limit
        {
            return Err(CommandError::new(format!(
                "stdout maxBuffer length exceeded ({})",
                stdout_bytes.len()
            )));
        }
        Ok(CommandOutput {
            stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
            stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
        })
    }
}

pub fn process_runner() -> &'static ProcessRunner {
    static RUNNER: ProcessRunner = ProcessRunner;
    &RUNNER
}

pub fn full_commit_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() == 40 || bytes.len() == 64)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

/// ```typescript
/// localGit(root: string, args: string[]): string
/// ```
pub fn local_git(root: &str, args: &[String]) -> CoreResult<String> {
    local_git_with(process_runner(), root, args)
}

pub fn local_git_with(
    runner: &dyn CommandRunner,
    root: &str,
    args: &[String],
) -> CoreResult<String> {
    let request = CommandRequest::new("git", args, root)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .max_buffer(1024 * 1024);
    match runner.run(&request) {
        Ok(output) => Ok(output.stdout),
        Err(error) => {
            let detail = error
                .stderr
                .as_deref()
                .map(js_trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned);
            let message = detail.unwrap_or_else(|| {
                format!(
                    "git {} failed.",
                    args.first().map(String::as_str).unwrap_or("undefined")
                )
            });
            Err(diff_error(message))
        }
    }
}

/// ```typescript
/// validateLimit(last: number): void
/// ```
pub fn validate_limit(last: f64) -> CoreResult<()> {
    let safe = last.is_finite() && last.fract() == 0.0 && last.abs() <= 9_007_199_254_740_991.0;
    if !safe || last < 1.0 {
        return Err(diff_error(
            "Replay sample limit must be a positive integer.",
        ));
    }
    Ok(())
}

fn parentless_reason(text: &str) -> ReplaySampleReason {
    let headers = text.split("\n\n").next().unwrap_or("");
    if headers.lines().any(|line| line.starts_with("parent ")) {
        ReplaySampleReason::MissingHistory
    } else {
        ReplaySampleReason::RootCommit
    }
}

/// ```typescript
/// parentlessSample(root: string, head: string): ReplaySample
/// ```
pub fn parentless_sample(root: &str, head: &str) -> CoreResult<ReplaySample> {
    parentless_sample_with(process_runner(), root, head)
}

pub fn parentless_sample_with(
    runner: &dyn CommandRunner,
    root: &str,
    head: &str,
) -> CoreResult<ReplaySample> {
    let document = local_git_with(
        runner,
        root,
        &["cat-file".into(), "commit".into(), head.into()],
    )?;
    Ok(ReplaySample::unknown(
        head,
        ReplayUnit::Commit {
            head: head.to_owned(),
        },
        parentless_reason(&document),
    ))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalHistory {
    pub selection: ReplaySelection,
    pub samples: Vec<ReplaySample>,
}

/// ```typescript
/// localHistory(root: string, tip: string, last: number): { selection: Extract<ReplaySelection, { kind: "local" }>; samples: ReplaySample[] }
/// ```
pub fn local_history(root: &str, tip: &str, last: f64) -> CoreResult<LocalHistory> {
    local_history_with(process_runner(), root, tip, last)
}

pub fn local_history_with(
    runner: &dyn CommandRunner,
    root: &str,
    tip: &str,
    last: f64,
) -> CoreResult<LocalHistory> {
    validate_limit(last)?;
    let resolved_tip = js_trim(&local_git_with(
        runner,
        root,
        &[
            "rev-parse".into(),
            "--verify".into(),
            "--end-of-options".into(),
            format!("{tip}^{{commit}}"),
        ],
    )?)
    .to_owned();
    let depth = format!("-{}", last as i64);
    let log = local_git_with(
        runner,
        root,
        &[
            "log".into(),
            "--first-parent".into(),
            depth,
            "--format=%H %P".into(),
            resolved_tip.clone(),
            "--".into(),
        ],
    )?;
    let mut samples = Vec::new();
    for line in js_trim_end(&log).split('\n') {
        let mut parts = line.split(' ');
        let head = parts.next().unwrap_or("");
        let base = parts.next();
        if !full_commit_id(head) {
            return Err(diff_error("Git returned an invalid replay commit ID."));
        }
        if base.is_none_or(str::is_empty) {
            samples.push(parentless_sample_with(runner, root, head)?);
        } else {
            samples.push(ReplaySample::ready(
                head,
                ReplayUnit::Commit {
                    head: head.to_owned(),
                },
                ReplayRevisions {
                    base: base.unwrap_or("").to_owned(),
                    head: head.to_owned(),
                },
            ));
        }
    }
    Ok(LocalHistory {
        selection: ReplaySelection::Local {
            tip: resolved_tip,
            last: last as u64,
        },
        samples,
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteChange {
    pub number: u64,
    pub merged_at: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
}

impl RemoteChange {
    pub fn from_value(value: &Value) -> CoreResult<Self> {
        let number = value
            .get("number")
            .and_then(Value::as_f64)
            .filter(|number| number.is_finite() && number.fract() == 0.0 && *number >= 0.0)
            .map(|number| number as u64)
            .unwrap_or(0);
        let merged_at = value
            .get("mergedAt")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        Ok(Self {
            number,
            merged_at,
            base: value.get("base").and_then(Value::as_str).map(str::to_owned),
            head: value.get("head").and_then(Value::as_str).map(str::to_owned),
        })
    }
}

fn selection_limit(selection: &Value) -> f64 {
    selection
        .get("last")
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN)
}

fn compare_remote_changes(left: &RemoteChange, right: &RemoteChange) -> Ordering {
    let first = right.merged_at - left.merged_at;
    let difference = if first != 0.0 && !first.is_nan() {
        first
    } else {
        (right.number as f64) - (left.number as f64)
    };
    if difference < 0.0 {
        Ordering::Less
    } else if difference > 0.0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// ```typescript
/// remoteHistory(selection: RemoteSelection, acquire: (selection: RemoteSelection) => Promise<readonly RemoteChange[]>): Promise<ReplaySample[]>
/// ```
pub fn remote_history<F>(selection: &Value, acquire: F) -> CoreResult<Vec<ReplaySample>>
where
    F: FnOnce(&Value) -> CoreResult<Vec<RemoteChange>>,
{
    let last = selection_limit(selection);
    validate_limit(last)?;
    let changes = acquire(selection)?;
    sorted_remote_history(selection, last, changes)
}

fn sorted_remote_history(
    selection: &Value,
    last: f64,
    changes: Vec<RemoteChange>,
) -> CoreResult<Vec<ReplaySample>> {
    let mut ordered = changes;
    ordered.sort_by(compare_remote_changes);
    let limit = (last as u64).min(ordered.len() as u64) as usize;
    let mut received = HashSet::new();
    let mut samples = Vec::with_capacity(limit);
    for change in ordered.iter().take(limit) {
        samples.push(remote_sample(selection, change, &mut received)?);
    }
    Ok(samples)
}

/// Convenience entry point for injected `RemoteChange` JSON rows.
pub fn remote_history_from_changes(
    selection: &Value,
    changes: &[Value],
) -> CoreResult<Vec<ReplaySample>> {
    let parsed = changes
        .iter()
        .map(RemoteChange::from_value)
        .collect::<CoreResult<Vec<_>>>()?;
    remote_history(selection, move |_| Ok(parsed))
}

pub fn remote_history_from_typed(
    selection: &Value,
    changes: &[RemoteChange],
) -> CoreResult<Vec<ReplaySample>> {
    remote_history(selection, |_| Ok(changes.to_vec()))
}

/// ```typescript
/// remoteSample(selection: RemoteSelection, change: RemoteChange, received: Set<number>): ReplaySample
/// ```
pub fn remote_sample(
    selection: &Value,
    change: &RemoteChange,
    received: &mut HashSet<u64>,
) -> CoreResult<ReplaySample> {
    let provider = selection
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or("");
    let repository = selection
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or("");
    let id = format!("{provider}:{repository}#{}", change.number);
    let number = change.number;
    let unit = if provider == "github" {
        ReplayUnit::PullRequest { number }
    } else {
        ReplayUnit::MergeRequest { number }
    };
    if received.contains(&number) {
        return Ok(ReplaySample::excluded(
            id,
            unit,
            ReplaySampleReason::DuplicateRequest,
        ));
    }
    received.insert(number);
    let base_ok = change
        .base
        .as_deref()
        .is_some_and(|base| !base.is_empty() && full_commit_id(base));
    if !base_ok {
        return Ok(ReplaySample::unknown(
            id,
            unit,
            ReplaySampleReason::MissingBase,
        ));
    }
    let head = change.head.as_deref().unwrap_or("");
    if head.is_empty() || !full_commit_id(head) {
        return Ok(ReplaySample::unknown(
            id,
            unit,
            ReplaySampleReason::MissingHead,
        ));
    }
    Ok(ReplaySample::ready(
        id,
        unit,
        ReplayRevisions {
            base: change.base.clone().unwrap_or_default(),
            head: head.to_owned(),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Mutex;

    struct MockRunner {
        responses: Mutex<Vec<(&'static str, Result<CommandOutput, CommandError>)>>,
        calls: Mutex<Vec<CommandRequest>>,
    }

    impl MockRunner {
        fn new(responses: Vec<(&'static str, Result<CommandOutput, CommandError>)>) -> Self {
            Self {
                responses: Mutex::new(responses),
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl CommandRunner for MockRunner {
        fn run(&self, request: &CommandRequest) -> Result<CommandOutput, CommandError> {
            self.calls.lock().unwrap().push(request.clone());
            let mut responses = self.responses.lock().unwrap();
            if responses.is_empty() {
                return Ok(CommandOutput {
                    stdout: String::new(),
                    stderr: String::new(),
                });
            }
            let (needle, response) = responses.remove(0);
            let joined = request.args.join(" ");
            if needle.is_empty() || joined.contains(needle) {
                response
            } else {
                panic!("unexpected command: {joined}");
            }
        }
    }

    fn ok(stdout: &str) -> Result<CommandOutput, CommandError> {
        Ok(CommandOutput {
            stdout: stdout.into(),
            stderr: String::new(),
        })
    }

    #[test]
    fn local_git_reports_trimmed_stderr_or_fallback() {
        let runner = MockRunner::new(vec![
            (
                "",
                Err(CommandError {
                    message: "failed".into(),
                    stderr: Some("  fatal: bad revision\n".into()),
                }),
            ),
            (
                "",
                Err(CommandError {
                    message: "failed".into(),
                    stderr: Some("   ".into()),
                }),
            ),
        ]);
        let error = local_git_with(&runner, "/repo", &["rev-parse".into()]).unwrap_err();
        assert_eq!(error.name, "DiffError");
        assert_eq!(error.message, "fatal: bad revision");
        let error = local_git_with(&runner, "/repo", &["show".into()]).unwrap_err();
        assert_eq!(error.message, "git show failed.");
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls[0].env.len(), 2);
        assert_eq!(calls[0].root, "/repo");
    }

    #[test]
    fn validates_sample_limit_like_safe_integer() {
        assert!(validate_limit(1.0).is_ok());
        for bad in [
            0.0,
            -1.0,
            1.5,
            f64::NAN,
            f64::INFINITY,
            9_007_199_254_740_992.0,
        ] {
            let error = validate_limit(bad).unwrap_err();
            assert_eq!(error.name, "DiffError");
            assert_eq!(
                error.message,
                "Replay sample limit must be a positive integer."
            );
        }
    }

    #[test]
    fn local_history_builds_parentless_and_ready_samples() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let root = "c".repeat(40);
        let log = format!("{head} {base} 1234\n{root} ");
        let runner = MockRunner::new(vec![
            ("--verify", ok(&format!("{head}\n"))),
            ("--format=%H %P", ok(&log)),
            ("cat-file", ok("tree abc\nparent xyz\n\nmessage\n")),
        ]);
        let history = local_history_with(&runner, "/repo", "HEAD", 2.0).unwrap();
        assert_eq!(
            history.selection,
            ReplaySelection::Local {
                tip: head.clone(),
                last: 2
            }
        );
        assert_eq!(
            serde_json::to_value(&history.samples).unwrap(),
            json!([
                {
                    "id": head,
                    "unit": {"kind": "commit", "head": head},
                    "state": "ready",
                    "revisions": {"base": base, "head": head}
                },
                {
                    "id": root,
                    "unit": {"kind": "commit", "head": root},
                    "state": "unknown",
                    "reason": "missing-history"
                }
            ])
        );
    }

    #[test]
    fn local_history_rejects_invalid_commit_ids() {
        let runner = MockRunner::new(vec![
            ("--verify", ok("tip\n")),
            ("--format=%H %P", ok("not-a-commit \n")),
        ]);
        let error = local_history_with(&runner, "/repo", "HEAD", 1.0).unwrap_err();
        assert_eq!(error.message, "Git returned an invalid replay commit ID.");
    }

    #[test]
    fn remote_history_sorts_limits_and_marks_reasons() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let selection = json!({
            "kind": "remote",
            "provider": "gitlab",
            "repository": "group/project",
            "last": 4
        });
        let changes = vec![
            json!({"number": 2, "mergedAt": 20}),
            json!({"number": 3, "mergedAt": 20, "base": base, "head": head}),
            json!({"number": 3, "mergedAt": 19, "base": base, "head": head}),
            json!({"number": 4, "mergedAt": 18, "base": base, "head": "branch"}),
            json!({"number": 1, "mergedAt": 10, "base": base, "head": head}),
        ];
        let samples = remote_history_from_changes(&selection, &changes).unwrap();
        assert_eq!(samples.len(), 4);
        assert_eq!(samples[0].id, "gitlab:group/project#3");
        assert_eq!(
            samples[0].state,
            crate::port::policy_replay::contracts::ReplaySampleState::Ready
        );
        assert_eq!(samples[1].reason, Some(ReplaySampleReason::MissingBase));
        assert_eq!(
            samples[2].reason,
            Some(ReplaySampleReason::DuplicateRequest)
        );
        assert_eq!(samples[3].reason, Some(ReplaySampleReason::MissingHead));

        let invalid = json!({
            "kind": "remote", "provider": "github", "repository": "o/r", "last": 0
        });
        let error = remote_history_from_changes(&invalid, &[]).unwrap_err();
        assert_eq!(
            error.message,
            "Replay sample limit must be a positive integer."
        );
    }
}
