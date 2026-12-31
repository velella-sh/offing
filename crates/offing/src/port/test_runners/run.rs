//! Scaffold for `src/test-runners/run.ts`.

const SOURCE: &str = "src/test-runners/run.ts";

/// ```typescript
/// captureLog()
/// ```
pub fn capture_log() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "captureLog")
}

/// ```typescript
/// write(chunk: Uint8Array): void
/// ```
pub fn capture_log_write(_chunk_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// finish(): Log
/// ```
pub fn capture_log_finish() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// filterLog(filter?: TestLogFilter): ReturnType<typeof captureLog>
/// ```
pub fn filter_log(_filter_1: Option<&serde_json::Value>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "filterLog")
}

/// ```typescript
/// write(chunk)
/// ```
pub fn filter_log_write(_chunk_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// finish()
/// ```
pub fn filter_log_finish() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// summarizeReports(reports: readonly string[], candidates: ReadonlySet<string>)
/// ```
pub fn summarize_reports(
    _reports_1: &[String],
    _candidates_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "summarizeReports")
}

/// ```typescript
/// runAttempt(command: Command, execute: TestExecutor, timeoutMs: number, candidates: ReadonlySet<string>, filter?: TestLogFilter): Promise<{ attempt: Attempt; repaired: Set<string> }>
/// ```
pub fn run_attempt(
    _command_1: &serde_json::Value,
    _execute_2: &serde_json::Value,
    _timeout_ms_3: f64,
    _candidates_4: &serde_json::Value,
    _filter_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runAttempt")
}

/// ```typescript
/// callback_118_5(error: unknown): Execution
/// ```
pub fn run_attempt_callback_118_5(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_5")
}

/// ```typescript
/// runApprovedTest(command: Command, execute: TestExecutor, timeoutMs: number, deadline = Infinity, filter?: TestLogFilter): Promise<TestRun>
/// ```
pub fn run_approved_test(
    _command_1: &serde_json::Value,
    _execute_2: &serde_json::Value,
    _timeout_ms_3: f64,
    _deadline_4: Option<&serde_json::Value>,
    _filter_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runApprovedTest")
}

/// ```typescript
/// remaining()
/// ```
pub fn run_approved_test_remaining() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remaining")
}

/// ```typescript
/// callback_162_40(failure)
/// ```
pub fn run_approved_test_callback_162_40(
    _failure_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_40")
}
