//! Scaffold for `src/github-action/ci.ts`.

const SOURCE: &str = "src/github-action/ci.ts";

/// ```typescript
/// decide(input: GateOptions, env: NodeJS.ProcessEnv, event: unknown): Promise<GateResult>
/// ```
pub fn decide(
    _input_1: &serde_json::Value,
    _env_2: &serde_json::Value,
    _event_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decide")
}

/// ```typescript
/// callback_13_95(value)
/// ```
pub fn decide_callback_13_95(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_95")
}

/// ```typescript
/// runGitHubCiGate(env: NodeJS.ProcessEnv): Promise<void>
/// ```
pub fn run_git_hub_ci_gate(_env_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "runGitHubCiGate")
}
