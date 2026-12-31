//! Scaffold for `src/github-action/release-gate.ts`.

const SOURCE: &str = "src/github-action/release-gate.ts";

/// ```typescript
/// readReleaseGateDays(value: string | undefined): number | undefined
/// ```
pub fn read_release_gate_days(_value_1: Option<&str>) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "readReleaseGateDays")
}

/// ```typescript
/// runReleaseGate(root: string, options: GitHubActionOptions, policy: LifecyclePolicy | undefined, today: string): Promise<GateDecision | undefined>
/// ```
pub fn run_release_gate(
    _root_1: &str,
    _options_2: &serde_json::Value,
    _policy_3: Option<&crate::types::LifecyclePolicy>,
    _today_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "runReleaseGate")
}

/// ```typescript
/// releaseGateSummary(decision: GateDecision | undefined): string
/// ```
pub fn release_gate_summary(_decision_1: Option<&serde_json::Value>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "releaseGateSummary")
}

/// ```typescript
/// callback_46_10(line)
/// ```
pub fn release_gate_summary_callback_46_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_10")
}
