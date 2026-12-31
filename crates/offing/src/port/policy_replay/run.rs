//! Scaffold for `src/policy-replay/run.ts`.

const SOURCE: &str = "src/policy-replay/run.ts";

/// ```typescript
/// timing(metrics: Metrics)
/// ```
pub fn timing(_metrics_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "timing")
}

/// ```typescript
/// callback_36_46(a, b)
/// ```
pub fn timing_callback_36_46(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_46")
}

/// ```typescript
/// errorMessage(error: unknown): string
/// ```
pub fn error_message(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "errorMessage")
}

/// ```typescript
/// scanAndTime<Scan, Decision>(options: ReplayRunOptions<Scan, Decision>, revisions: ReplayRevisions, signal: AbortSignal, metrics: Metrics): Promise<Scanned<Scan> | undefined>
/// ```
pub fn scan_and_time(
    _options_1: &serde_json::Value,
    _revisions_2: &serde_json::Value,
    _signal_3: &serde_json::Value,
    _metrics_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scanAndTime")
}

/// ```typescript
/// beforeDeadline<T>(work: Promise<T>, signal: AbortSignal): Promise<T | undefined>
/// ```
pub fn before_deadline(
    _work_1: &serde_json::Value,
    _signal_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "beforeDeadline")
}

/// ```typescript
/// cancel()
/// ```
pub fn before_deadline_cancel() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cancel")
}

/// ```typescript
/// callback_71_42(resolve)
/// ```
pub fn before_deadline_callback_71_42(
    _resolve_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_42")
}

/// ```typescript
/// callback_72_14()
/// ```
pub fn before_deadline_callback_71_42_callback_72_14() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_14")
}

/// ```typescript
/// scans<Scan, Decision>(options: ReplayRunOptions<Scan, Decision>, signal: AbortSignal, metrics: Metrics)
/// ```
pub fn scans(
    _options_1: &serde_json::Value,
    _signal_2: &serde_json::Value,
    _metrics_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scans")
}

/// ```typescript
/// callback_84_10(revisions: ReplayRevisions): Promise<Scanned<Scan> | undefined>
/// ```
pub fn scans_callback_84_10(
    _revisions_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "callback_84_10")
}

/// ```typescript
/// evaluateSample<Scan, Decision>(sample: ReadySample, result: Scanned<Scan> | undefined, options: ReplayRunOptions<Scan, Decision>): Outcome<Scan, Decision>
/// ```
pub fn evaluate_sample(
    _sample_1: &serde_json::Value,
    _result_2: Option<&serde_json::Value>,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateSample")
}

/// ```typescript
/// callback_113_44(policy)
/// ```
pub fn evaluate_sample_callback_113_44(
    _policy_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_44")
}

/// ```typescript
/// initialOutcome<Scan, Decision>(sample: ReplaySample): Outcome<Scan, Decision>
/// ```
pub fn initial_outcome(_sample_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initialOutcome")
}

/// ```typescript
/// runReplay<Scan, Decision>(samples: readonly ReplaySample[], options: ReplayRunOptions<Scan, Decision>)
/// ```
pub fn run_replay(
    _samples_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runReplay")
}

/// ```typescript
/// worker(): Promise<void>
/// ```
pub fn run_replay_worker() -> crate::StubResult<()> {
    crate::stub(SOURCE, "worker")
}

/// ```typescript
/// callback_152_64(outcome)
/// ```
pub fn run_replay_callback_152_64(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_64")
}
