//! Port of `src/policy-replay/remote.ts`.

use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{NaiveDate, NaiveDateTime};
use regex::Regex;
use serde_json::{Map, Value, json};

use crate::port::diff::diff_error;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::policy_replay::contracts::ReplaySample;
use crate::port::policy_replay::history::{
    CommandError, CommandOutput, CommandRequest, CommandRunner, RemoteChange, full_commit_id,
    process_runner, remote_history,
};
use crate::port::required::{CoreResult, JsError, js_number, js_string};
use crate::types::ScanFileSystem;

pub type ProviderSample = RemoteChange;

fn selection_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)^(github|gitlab):([a-z0-9_.-]+(?:/[a-z0-9_.-]+)+)$").unwrap()
    })
}

/// ```typescript
/// remoteSelection(input: string, last: number): RemoteSelection
/// ```
pub fn remote_selection(input: &str, last: f64) -> CoreResult<Value> {
    let invalid = || diff_error("--remote needs github:owner/repository or gitlab:group/project.");
    let captures = selection_pattern().captures(input).ok_or_else(invalid)?;
    let provider = captures
        .get(1)
        .map(|value| value.as_str().to_ascii_lowercase())
        .unwrap_or_default();
    let repository = captures
        .get(2)
        .map(|value| value.as_str().to_owned())
        .unwrap_or_default();
    let parts: Vec<&str> = repository.split('/').collect();
    let bad_part = parts
        .iter()
        .any(|part| *part == "." || *part == ".." || part.starts_with('-'));
    if repository.is_empty()
        || (provider != "github" && provider != "gitlab")
        || bad_part
        || (provider == "github" && parts.len() != 2)
    {
        return Err(invalid());
    }
    Ok(json!({
        "kind": "remote",
        "provider": provider,
        "repository": repository,
        "last": velella_ebb::validate::js::number(last),
    }))
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

fn is_falsy(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(flag) => !*flag,
        Value::Number(number) => number.as_f64() == Some(0.0),
        Value::String(text) => text.is_empty(),
        _ => false,
    }
}

/// ```typescript
/// object(value: unknown): Record<string, unknown>
/// ```
pub fn object(value: &Value) -> CoreResult<&Map<String, Value>> {
    if !is_record(value) {
        return Err(diff_error("Invalid provider response."));
    }
    value
        .as_object()
        .ok_or_else(|| diff_error("Invalid provider response."))
}

/// ```typescript
/// verifiedRef(value: unknown): string | undefined
/// ```
pub fn verified_ref(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|text| full_commit_id(text))
        .map(str::to_owned)
}

fn parse_js_date_millis(text: &str) -> Option<f64> {
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(text) {
        return Some(parsed.timestamp_millis() as f64);
    }
    if let Ok(date) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        let instant = date.and_hms_opt(0, 0, 0)?;
        return Some(instant.and_utc().timestamp_millis() as f64);
    }
    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S%.f"] {
        if let Ok(instant) = NaiveDateTime::parse_from_str(text, format) {
            return Some(instant.and_utc().timestamp_millis() as f64);
        }
    }
    if let Some((date, time)) = text.split_once(' ') {
        let normalized = format!("{date}T{time}");
        if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(&normalized) {
            return Some(parsed.timestamp_millis() as f64);
        }
    }
    None
}

fn provider_number(value: Option<&Value>) -> Option<u64> {
    let number = value?.as_f64()?;
    if !number.is_finite()
        || number.fract() != 0.0
        || number.abs() > 9_007_199_254_740_991.0
        || number < 1.0
    {
        return None;
    }
    Some(number as u64)
}

/// ```typescript
/// providerRow(value: unknown, github: boolean): ProviderSample
/// ```
pub fn provider_row(value: &Value, github: bool) -> CoreResult<ProviderSample> {
    let entry = object(value)?;
    let number = provider_number(entry.get(if github { "number" } else { "iid" }))
        .ok_or_else(|| diff_error("Provider returned invalid replay sample metadata."))?;
    let merged = entry.get(if github { "mergedAt" } else { "merged_at" });
    let merged_at = match merged {
        Some(Value::String(text)) => parse_js_date_millis(text),
        _ => None,
    }
    .filter(|value| value.is_finite())
    .ok_or_else(|| diff_error("Provider returned invalid replay sample metadata."))?;
    let refs = if github {
        None
    } else {
        match entry.get("diff_refs") {
            None => None,
            Some(value) if is_falsy(value) => None,
            Some(value) => Some(object(value)?),
        }
    };
    let (base, head) = if github {
        (
            entry.get("baseRefOid").and_then(verified_ref),
            entry.get("headRefOid").and_then(verified_ref),
        )
    } else {
        let base_key = refs.and_then(|refs| refs.get("base_sha"));
        let head_key = refs.and_then(|refs| refs.get("head_sha"));
        (
            base_key.and_then(verified_ref),
            head_key.and_then(verified_ref),
        )
    };
    Ok(ProviderSample {
        number,
        merged_at,
        base,
        head,
    })
}

fn encode_uri_component(text: &str) -> String {
    const KEEP: &[u8] = b"-_.!~*'()";
    let mut output = String::new();
    for byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || KEEP.contains(byte) {
            output.push(*byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

fn last_as_text(selection: &Value) -> String {
    match selection.get("last") {
        Some(value) => value
            .as_f64()
            .map(js_number)
            .unwrap_or_else(|| js_string(Some(value))),
        None => "undefined".into(),
    }
}

/// ```typescript
/// listSamples(root: string, selection: RemoteSelection, signal: AbortSignal): Promise<ProviderSample[]>
/// ```
pub fn list_samples(
    root: &str,
    selection: &Value,
    runner: &dyn CommandRunner,
) -> CoreResult<Vec<ProviderSample>> {
    let repository = selection
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or("");
    let last = last_as_text(selection);
    let github = selection.get("provider").and_then(Value::as_str) == Some("github");
    let args: Vec<String> = if github {
        vec![
            "pr".into(),
            "list".into(),
            "--repo".into(),
            format!("github.com/{repository}"),
            "--state".into(),
            "merged".into(),
            "--search".into(),
            "sort:merged-desc".into(),
            "--limit".into(),
            last,
            "--json".into(),
            "number,mergedAt,baseRefOid,headRefOid".into(),
        ]
    } else {
        vec![
            "api".into(),
            "--hostname".into(),
            "gitlab.com".into(),
            format!(
                "projects/{}/merge_requests?state=merged&order_by=merged_at&sort=desc&per_page={last}",
                encode_uri_component(repository)
            ),
        ]
    };
    let program = if github { "gh" } else { "glab" };
    let request = CommandRequest::new(program, &args, root)
        .max_buffer(8 * 1024 * 1024)
        .timeout_ms(60_000);
    let output = runner.run(&request).map_err(command_error)?;
    let result: Value = serde_json::from_str(&output.stdout)
        .map_err(|error| JsError::syntax_error(error.to_string()))?;
    let Some(items) = result.as_array() else {
        return Err(diff_error(
            "Provider returned an invalid replay sample list.",
        ));
    };
    let rows = items
        .iter()
        .map(|item| provider_row(item, github))
        .collect::<CoreResult<Vec<_>>>()?;
    if github {
        return Ok(rows);
    }
    Ok(rows
        .into_iter()
        .map(|row| gitlab_revisions_with(runner, root, repository, row))
        .collect())
}

fn command_error(error: CommandError) -> JsError {
    JsError::error(error.message)
}

/// ```typescript
/// gitlabRevisions(root: string, repository: string, row: ProviderSample, signal: AbortSignal)
/// ```
pub fn gitlab_revisions(
    root: &str,
    repository: &str,
    row: &ProviderSample,
    runner: &dyn CommandRunner,
) -> ProviderSample {
    gitlab_revisions_with(runner, root, repository, row.clone())
}

fn gitlab_revisions_with(
    runner: &dyn CommandRunner,
    root: &str,
    repository: &str,
    row: ProviderSample,
) -> ProviderSample {
    if row.base.is_some() && row.head.is_some() {
        return row;
    }
    let args = vec![
        "api".into(),
        "--hostname".into(),
        "gitlab.com".into(),
        format!(
            "projects/{}/merge_requests/{}",
            encode_uri_component(repository),
            row.number
        ),
    ];
    let request = CommandRequest::new("glab", &args, root)
        .max_buffer(1024 * 1024)
        .timeout_ms(60_000);
    let Ok(output) = runner.run(&request) else {
        return row;
    };
    let Ok(details) = serde_json::from_str::<Value>(&output.stdout) else {
        return row;
    };
    provider_row(&details, false).unwrap_or(row)
}

/// ```typescript
/// acquireGit(root: string, signal: AbortSignal, args: string[])
/// ```
pub fn acquire_git(
    root: &str,
    args: &[String],
    runner: &dyn CommandRunner,
) -> CoreResult<CommandOutput> {
    let request = CommandRequest::new("git", args, root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .max_buffer(1024 * 1024)
        .timeout_ms(60_000);
    runner.run(&request).map_err(command_error)
}

/// ```typescript
/// fetchObject(root: string, url: string, sha: string | undefined, signal: AbortSignal)
/// ```
pub fn fetch_object(
    root: &str,
    url: &str,
    sha: Option<&str>,
    runner: &dyn CommandRunner,
) -> Option<String> {
    let sha = sha?;
    let args: Vec<String> = vec![
        "-c".into(),
        "protocol.allow=never".into(),
        "-c".into(),
        "protocol.https.allow=always".into(),
        "fetch".into(),
        "--no-tags".into(),
        "--no-recurse-submodules".into(),
        "--depth=1".into(),
        "--".into(),
        url.into(),
        sha.into(),
    ];
    acquire_git(root, &args, runner).ok()?;
    Some(sha.to_owned())
}

fn acquire_ref(
    runner: &dyn CommandRunner,
    root: &str,
    url: &str,
    sha: Option<&str>,
    acquired: &mut HashMap<String, Option<String>>,
) -> Option<String> {
    let sha = sha?;
    if !acquired.contains_key(sha) {
        let fetched = fetch_object(root, url, Some(sha), runner);
        acquired.insert(sha.to_owned(), fetched);
    }
    acquired.get(sha).cloned().flatten()
}

fn last_take(selection: &Value, len: usize) -> usize {
    let last = selection.get("last").and_then(Value::as_f64).unwrap_or(0.0);
    if !last.is_finite() || last <= 0.0 {
        return 0;
    }
    (last as u64).min(len as u64) as usize
}

#[derive(Debug)]
pub struct RemoteCheckout {
    pub root: String,
    pub samples: Vec<ReplaySample>,
}

impl RemoteCheckout {
    pub fn close(&self) -> CoreResult<()> {
        NodeFileSystem
            .remove(&self.root)
            .map_err(|error| JsError::error(error.to_string()))
    }
}

impl Drop for RemoteCheckout {
    fn drop(&mut self) {
        let _ = NodeFileSystem.remove(&self.root);
    }
}

/// ```typescript
/// acquireRemoteHistory(selection: RemoteSelection): Promise<RemoteCheckout>
/// ```
pub fn acquire_remote_history(selection: &Value) -> CoreResult<RemoteCheckout> {
    acquire_remote_history_with(process_runner(), selection)
}

pub fn acquire_remote_history_with(
    runner: &dyn CommandRunner,
    selection: &Value,
) -> CoreResult<RemoteCheckout> {
    let root = NodeFileSystem
        .make_temporary_directory("offing-replay-remote-")
        .map_err(|error| JsError::error(error.to_string()))?;
    let provider = selection
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or("");
    let repository = selection
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or("");
    let url = format!("https://{provider}.com/{repository}.git");
    let result = (|| -> CoreResult<Vec<ReplaySample>> {
        acquire_git(
            &root,
            &["init".into(), "--bare".into(), "--template=".into()],
            runner,
        )?;
        remote_history(selection, |incoming| {
            let rows = list_samples(&root, incoming, runner)?;
            let take = last_take(incoming, rows.len());
            let mut acquired: HashMap<String, Option<String>> = HashMap::new();
            let mut results = Vec::with_capacity(take);
            for row in rows.iter().take(take) {
                let base = acquire_ref(runner, &root, &url, row.base.as_deref(), &mut acquired);
                let head = acquire_ref(runner, &root, &url, row.head.as_deref(), &mut acquired);
                results.push(ProviderSample {
                    number: row.number,
                    merged_at: row.merged_at,
                    base,
                    head,
                });
            }
            Ok(results)
        })
    })();
    match result {
        Ok(samples) => Ok(RemoteCheckout { root, samples }),
        Err(error) => {
            let _ = NodeFileSystem.remove(&root);
            Err(diff_error(format!(
                "Cannot acquire remote history: {}",
                error.message
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::policy_replay::contracts::{ReplaySampleReason, ReplaySampleState};
    use serde_json::json;
    use std::sync::Mutex;

    type MockHandler = dyn Fn(&CommandRequest) -> Result<CommandOutput, CommandError> + Send + Sync;

    struct MockRunner {
        handler: Box<MockHandler>,
        calls: Mutex<Vec<CommandRequest>>,
    }

    impl MockRunner {
        fn new(
            handler: impl Fn(&CommandRequest) -> Result<CommandOutput, CommandError>
            + Send
            + Sync
            + 'static,
        ) -> Self {
            Self {
                handler: Box::new(handler),
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl CommandRunner for MockRunner {
        fn run(&self, request: &CommandRequest) -> Result<CommandOutput, CommandError> {
            self.calls.lock().unwrap().push(request.clone());
            (self.handler)(request)
        }
    }

    fn output(stdout: &str) -> Result<CommandOutput, CommandError> {
        Ok(CommandOutput {
            stdout: stdout.into(),
            stderr: String::new(),
        })
    }

    #[test]
    fn remote_selection_accepts_and_refuses_inputs() {
        let github = remote_selection("GitHub:Owner/Repo", 2.0).unwrap();
        assert_eq!(
            github,
            json!({
                "kind": "remote",
                "provider": "github",
                "repository": "Owner/Repo",
                "last": 2
            })
        );
        let gitlab = remote_selection("gitlab:group/sub/repo", 10.0).unwrap();
        assert_eq!(gitlab["repository"], json!("group/sub/repo"));
        for bad in [
            "bitbucket:owner/repo",
            "github:owner",
            "gitlab:group/-bad",
            "github:owner/../project",
        ] {
            let error = remote_selection(bad, 2.0).unwrap_err();
            assert_eq!(error.name, "DiffError");
            assert_eq!(
                error.message,
                "--remote needs github:owner/repository or gitlab:group/project."
            );
        }
    }

    #[test]
    fn provider_rows_validate_metadata_and_refs() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let github = provider_row(
            &json!({
                "number": 7,
                "mergedAt": "2026-12-27",
                "baseRefOid": base,
                "headRefOid": "branch"
            }),
            true,
        )
        .unwrap();
        assert_eq!(github.number, 7);
        assert_eq!(github.base.as_deref(), Some(base.as_str()));
        assert_eq!(github.head, None);
        assert_eq!(github.merged_at, 1_798_329_600_000.0);

        let gitlab = provider_row(
            &json!({
                "iid": 12,
                "merged_at": "2026-12-27T00:00:00Z",
                "diff_refs": {"base_sha": base, "head_sha": head}
            }),
            false,
        )
        .unwrap();
        assert_eq!(gitlab.number, 12);
        assert_eq!(gitlab.head.as_deref(), Some(head.as_str()));

        let missing_refs = provider_row(
            &json!({"iid": 12, "merged_at": "2026-12-27T00:00:00Z"}),
            false,
        )
        .unwrap();
        assert!(missing_refs.base.is_none() && missing_refs.head.is_none());

        assert_eq!(
            provider_row(&json!([]), true).unwrap_err().message,
            "Invalid provider response."
        );
        assert_eq!(
            provider_row(&json!({"number": 1.5, "mergedAt": "2026-12-27"}), true)
                .unwrap_err()
                .message,
            "Provider returned invalid replay sample metadata."
        );
        assert_eq!(
            provider_row(
                &json!({"iid": 2, "merged_at": "not a date", "diff_refs": {}}),
                false
            )
            .unwrap_err()
            .message,
            "Provider returned invalid replay sample metadata."
        );
        assert_eq!(
            provider_row(
                &json!({"iid": 2, "merged_at": "2026-12-27", "diff_refs": []}),
                false
            )
            .unwrap_err()
            .message,
            "Invalid provider response."
        );
    }

    #[test]
    fn lists_github_and_gitlab_samples_through_the_injected_runner() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let base_fixture = base.clone();
        let head_fixture = head.clone();
        let runner = MockRunner::new(move |request| match request.program.as_str() {
            "gh" => output(
                &json!([{
                    "number": 7,
                    "mergedAt": "2026-12-27",
                    "baseRefOid": base_fixture,
                    "headRefOid": base_fixture
                }])
                .to_string(),
            ),
            "glab" => {
                if request
                    .args
                    .last()
                    .is_some_and(|arg| arg.contains("/merge_requests/12"))
                {
                    output(
                        &json!({
                            "iid": 12,
                            "merged_at": "2026-12-27T00:00:00Z",
                            "diff_refs": {"base_sha": base_fixture, "head_sha": head_fixture}
                        })
                        .to_string(),
                    )
                } else {
                    output(&json!([{"iid": 12, "merged_at": "2026-12-27T00:00:00Z"}]).to_string())
                }
            }
            _ => unreachable!(),
        });
        let github_selection = json!({
            "kind": "remote", "provider": "github", "repository": "owner/project", "last": 1
        });
        let rows = list_samples("/tmp/root", &github_selection, &runner).unwrap();
        assert_eq!(rows[0].number, 7);
        assert_eq!(rows[0].base.as_deref(), Some(base.as_str()));
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls[0].program, "gh");
        assert_eq!(calls[0].args[0], "pr");
        drop(calls);

        let gitlab_selection = json!({
            "kind": "remote", "provider": "gitlab", "repository": "group/team/project", "last": 1
        });
        let rows = list_samples("/tmp/root", &gitlab_selection, &runner).unwrap();
        assert_eq!(rows[0].head.as_deref(), Some(head.as_str()));
        let calls = runner.calls.lock().unwrap();
        let glab_calls: Vec<&CommandRequest> = calls
            .iter()
            .filter(|request| request.program == "glab")
            .collect();
        assert_eq!(glab_calls.len(), 2);
        assert_eq!(
            glab_calls[0].args[3],
            "projects/group%2Fteam%2Fproject/merge_requests?state=merged&order_by=merged_at&sort=desc&per_page=1"
        );
    }

    #[test]
    fn acquires_remote_history_in_a_temporary_directory_and_closes_it() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let runner = MockRunner::new(move |request| {
            if request.program == "gh" {
                output(
                    &json!([{
                        "number": 7,
                        "mergedAt": "2026-12-27",
                        "baseRefOid": base,
                        "headRefOid": head
                    }])
                    .to_string(),
                )
            } else if matches!(
                request.args.first().map(String::as_str),
                Some("init" | "-c" | "fetch")
            ) {
                output("")
            } else {
                panic!("unexpected command: {:?}", request.args)
            }
        });
        let selection = json!({
            "kind": "remote", "provider": "github", "repository": "owner/project", "last": 1
        });
        let checkout = acquire_remote_history_with(&runner, &selection).unwrap();
        assert!(std::path::Path::new(&checkout.root).exists());
        assert_eq!(checkout.samples.len(), 1);
        assert_eq!(checkout.samples[0].state, ReplaySampleState::Ready);
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls[0].args, vec!["init", "--bare", "--template="]);
        assert!(calls.iter().any(|request| {
            request.args.contains(&"fetch".to_owned())
                && request.args.contains(&"--depth=1".to_owned())
                && request
                    .args
                    .contains(&"https://github.com/owner/project.git".to_owned())
        }));
        drop(calls);
        checkout.close().unwrap();
        assert!(!std::path::Path::new(&checkout.root).exists());
    }

    #[test]
    fn records_unavailable_objects_and_wraps_acquisition_failures() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let runner = MockRunner::new(move |request| {
            if request.program == "gh" {
                return output(
                    &json!([{
                        "number": 7,
                        "mergedAt": "2026-12-27",
                        "baseRefOid": base,
                        "headRefOid": head
                    }])
                    .to_string(),
                );
            }
            if request.args.first().map(String::as_str) == Some("-c") {
                return Err(CommandError {
                    message: "fatal: fetch failed".into(),
                    stderr: Some("fatal: fetch failed".into()),
                });
            }
            output("")
        });
        let selection = json!({
            "kind": "remote", "provider": "github", "repository": "owner/project", "last": 1
        });
        let checkout = acquire_remote_history_with(&runner, &selection).unwrap();
        assert_eq!(checkout.samples[0].state, ReplaySampleState::Unknown);
        assert_eq!(
            checkout.samples[0].reason,
            Some(ReplaySampleReason::MissingBase)
        );
        checkout.close().unwrap();

        let bad_runner = MockRunner::new(|request| {
            if request.program == "gh" {
                output("{\"not\":\"a list\"}")
            } else {
                output("")
            }
        });
        let error = acquire_remote_history_with(&bad_runner, &selection).unwrap_err();
        assert_eq!(error.name, "DiffError");
        assert_eq!(
            error.message,
            "Cannot acquire remote history: Provider returned an invalid replay sample list."
        );
        let calls = bad_runner.calls.lock().unwrap();
        assert_eq!(calls[0].args[0], "init");
        drop(calls);
    }
}
