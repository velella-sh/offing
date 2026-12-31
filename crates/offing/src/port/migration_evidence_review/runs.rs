//! Scaffold for `src/migration-evidence-review/runs.ts`.

const SOURCE: &str = "src/migration-evidence-review/runs.ts";

/// ```typescript
/// observeRun(target: RunTarget, evidence?: RunEvidence): RunObservation
/// ```
pub fn observe_run(
    _target_1: &serde_json::Value,
    _evidence_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "observeRun")
}

/// ```typescript
/// callback_38_5({ sha, path, job, trigger, combination, id })
/// ```
pub fn observe_run_callback_38_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_5")
}
