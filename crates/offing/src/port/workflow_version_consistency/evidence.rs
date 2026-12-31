//! Scaffold for `src/workflow-version-consistency/evidence.ts`.

const SOURCE: &str = "src/workflow-version-consistency/evidence.ts";

/// ```typescript
/// workflowConsistencyEvidence(base: readonly UpgradeOccurrence[], head: readonly UpgradeOccurrence[], upgrades: readonly ReviewedUpgrade[])
/// ```
pub fn workflow_consistency_evidence(
    _base_1: &[serde_json::Value],
    _head_2: &[serde_json::Value],
    _upgrades_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workflowConsistencyEvidence")
}

/// ```typescript
/// callback_10_61(left, right)
/// ```
pub fn workflow_consistency_evidence_callback_10_61(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_61")
}
