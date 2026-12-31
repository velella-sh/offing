//! Scaffold for `src/github-action/autopilot-tracking.ts`.

const SOURCE: &str = "src/github-action/autopilot-tracking.ts";

/// ```typescript
/// isIssue(value: unknown): value is Issue
/// ```
pub fn is_issue(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isIssue")
}

/// ```typescript
/// recordAutopilotOutcome(target: TrackingIssueTarget, wave: number | string, stopped: string | undefined): Promise<number | undefined>
/// ```
pub fn record_autopilot_outcome(
    _target_1: &serde_json::Value,
    _wave_2: &serde_json::Value,
    _stopped_3: Option<&str>,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "recordAutopilotOutcome")
}

/// ```typescript
/// callback_28_5(page)
/// ```
pub fn record_autopilot_outcome_callback_28_5(
    _page_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_5")
}

/// ```typescript
/// callback_37_5(candidate)
/// ```
pub fn record_autopilot_outcome_callback_37_5(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_5")
}
