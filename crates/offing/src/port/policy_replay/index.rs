//! Scaffold for `src/policy-replay/index.ts`.

const SOURCE: &str = "src/policy-replay/index.ts";

/// ```typescript
/// digest(value: unknown): string
/// ```
pub fn digest(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digest")
}

/// ```typescript
/// pinReplayInputs({ root, config }: ReplayOptions, today: string)
/// ```
pub fn pin_replay_inputs(
    _binding_1: &serde_json::Value,
    _today_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pinReplayInputs")
}

/// ```typescript
/// replay(options: ReplayOptions)
/// ```
pub fn replay(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replay")
}

/// ```typescript
/// evaluate(scan, policy, { evaluatedAt, engineVersion, ebbDataVersion }, scope)
/// ```
pub fn replay_evaluate(
    _scan_1: &serde_json::Value,
    _policy_2: &serde_json::Value,
    _binding_3: &serde_json::Value,
    _scope_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluate")
}
