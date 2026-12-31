//! Scaffold for `src/autopilot/state.ts`.

const SOURCE: &str = "src/autopilot/state.ts";

/// ```typescript
/// startRun(mode: AutopilotRun["mode"]): AutopilotRun
/// ```
pub fn start_run(_mode_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "startRun")
}

/// ```typescript
/// advanceRun(run: AutopilotRun, state: Exclude<State, "stopped"> | { stop: string }): void
/// ```
pub fn advance_run(
    _run_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "advanceRun")
}
