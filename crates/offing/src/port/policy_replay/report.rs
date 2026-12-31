//! Scaffold for `src/policy-replay/report.ts`.

const SOURCE: &str = "src/policy-replay/report.ts";

/// ```typescript
/// makeReplayReport(provenance: ReplayProvenance, policies: readonly ReplayPolicy[], run: ReplayRun)
/// ```
pub fn make_replay_report(
    _provenance_1: &serde_json::Value,
    _policies_2: &[serde_json::Value],
    _run_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makeReplayReport")
}

/// ```typescript
/// count(state: ReplayRun["outcomes"][number]["state"])
/// ```
pub fn make_replay_report_count(
    _state_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "count")
}

/// ```typescript
/// callback_13_25(outcome)
/// ```
pub fn make_replay_report_count_callback_13_25(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_25")
}

/// ```typescript
/// callback_14_42(outcome)
/// ```
pub fn make_replay_report_callback_14_42(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_42")
}

/// ```typescript
/// callback_25_30(policy)
/// ```
pub fn make_replay_report_callback_25_30(
    _policy_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_30")
}

/// ```typescript
/// callback_27_35(outcome)
/// ```
pub fn make_replay_report_callback_25_30_callback_27_35(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_35")
}

/// ```typescript
/// callback_29_13({ decision })
/// ```
pub fn make_replay_report_callback_25_30_callback_27_35_callback_29_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_13")
}

/// ```typescript
/// callback_42_31(outcome)
/// ```
pub fn make_replay_report_callback_42_31(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_31")
}

/// ```typescript
/// countFindings(outcomes: Extract<ReplayRun["outcomes"][number], { state: "evaluated" }>[])
/// ```
pub fn count_findings(_outcomes_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "countFindings")
}

/// ```typescript
/// suggestion(benchmark: ReplayBenchmark): { mode: "observe" | "protect"; reason: string }
/// ```
pub fn suggestion(_benchmark_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "suggestion")
}

/// ```typescript
/// callback_79_31({ policy, blocked })
/// ```
pub fn suggestion_callback_79_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_31")
}

/// ```typescript
/// renderReplayMarkdown(report: ReplayReport): string
/// ```
pub fn render_replay_markdown(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderReplayMarkdown")
}

/// ```typescript
/// callback_89_5({ policy, blocked })
/// ```
pub fn render_replay_markdown_callback_89_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_5")
}

/// ```typescript
/// compareSavedReplay(current: ReplayReport, path: string)
/// ```
pub fn compare_saved_replay(
    _current_1: &serde_json::Value,
    _path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareSavedReplay")
}

/// ```typescript
/// reason(message: string)
/// ```
pub fn compare_saved_replay_reason(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reason")
}

/// ```typescript
/// callback_138_51({ policy })
/// ```
pub fn compare_saved_replay_callback_138_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_51")
}

/// ```typescript
/// callback_139_53({ policy })
/// ```
pub fn compare_saved_replay_callback_139_53(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_53")
}

/// ```typescript
/// sampleSignature(report: ReplayReport)
/// ```
pub fn sample_signature(_report_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sampleSignature")
}

/// ```typescript
/// callback_153_29({ sample, state })
/// ```
pub fn sample_signature_callback_153_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_29")
}

/// ```typescript
/// parseReplay(value: unknown): Promise<ReplayReport | undefined>
/// ```
pub fn parse_replay(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseReplay")
}
