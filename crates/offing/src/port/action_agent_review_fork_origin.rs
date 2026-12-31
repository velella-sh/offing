//! Scaffold for `src/action-agent-review-fork-origin.ts`.

const SOURCE: &str = "src/action-agent-review-fork-origin.ts";

/// ```typescript
/// repository(value: unknown): Repository | undefined
/// ```
pub fn repository(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "repository")
}

/// ```typescript
/// sameRepository(left: Repository | undefined, right: Repository): boolean
/// ```
pub fn same_repository(
    _left_1: Option<&serde_json::Value>,
    _right_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sameRepository")
}

/// ```typescript
/// sameWorkflowPath(value: unknown): boolean
/// ```
pub fn same_workflow_path(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sameWorkflowPath")
}

/// ```typescript
/// usableRun(row: RecordValue): boolean
/// ```
pub fn usable_run(_row_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "usableRun")
}

/// ```typescript
/// readRun(value: unknown, expected: Repository): RunProvenance | undefined
/// ```
pub fn read_run(
    _value_1: &serde_json::Value,
    _expected_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readRun")
}

/// ```typescript
/// sameRun(a: RunProvenance, b: RunProvenance): boolean
/// ```
pub fn same_run(_a_1: &serde_json::Value, _b_2: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sameRun")
}

/// ```typescript
/// matchOpenPullRequest(value: unknown, run: RunProvenance)
/// ```
pub fn match_open_pull_request(
    _value_1: &serde_json::Value,
    _run_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchOpenPullRequest")
}

/// ```typescript
/// announcedForkRun(env: ForkReviewEnv)
/// ```
pub fn announced_fork_run(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "announcedForkRun")
}

/// ```typescript
/// api(path: string)
/// ```
pub fn announced_fork_run_api(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "api")
}

/// ```typescript
/// confirmedPullRequest(run: RunProvenance, api: (path: string) => Promise<unknown>)
/// ```
pub fn confirmed_pull_request(
    _run_1: &serde_json::Value,
    _api_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "confirmedPullRequest")
}

/// ```typescript
/// callback_134_38(candidate)
/// ```
pub fn confirmed_pull_request_callback_134_38(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_38")
}

/// ```typescript
/// authorizeForkRun(env: ForkReviewEnv): Promise<AuthorizedForkRun | undefined>
/// ```
pub fn authorize_fork_run(
    _env_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "authorizeForkRun")
}
