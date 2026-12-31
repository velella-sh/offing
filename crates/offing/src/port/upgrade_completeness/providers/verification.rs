//! Scaffold for `src/upgrade-completeness/providers/verification.ts`.

const SOURCE: &str = "src/upgrade-completeness/providers/verification.ts";

/// ```typescript
/// verificationSnapshot(root: string, workflows: readonly WorkflowSnapshot[], occurrences: readonly UpgradeOccurrence[])
/// ```
pub fn verification_snapshot(
    _root_1: &str,
    _workflows_2: &[serde_json::Value],
    _occurrences_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verificationSnapshot")
}

/// ```typescript
/// reviewVerification({ base, head, before, after, groups, runEvidence }: Comparison)
/// ```
pub fn review_verification(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewVerification")
}
