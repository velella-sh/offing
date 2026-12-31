//! Scaffold for `src/merge-result-review/trees.ts`.

const SOURCE: &str = "src/merge-result-review/trees.ts";

/// ```typescript
/// resolveComparisonCommit(root: string, ref: string): string
/// ```
pub fn resolve_comparison_commit(_root_1: &str, _ts_ref_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "resolveComparisonCommit")
}

/// ```typescript
/// validRelationships(root: string, refs: ClaimedRefs): boolean
/// ```
pub fn valid_relationships(_root_1: &str, _refs_2: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validRelationships")
}

/// ```typescript
/// verifyResultTree(root: string, refs: MergeRefs): VerifiedResult
/// ```
pub fn verify_result_tree(
    _root_1: &str,
    _refs_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyResultTree")
}

/// ```typescript
/// signature(occurrence: UpgradeOccurrence): string
/// ```
pub fn signature(_occurrence_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "signature")
}

/// ```typescript
/// destinationOnly(original: readonly UpgradeOccurrence[], destination: readonly UpgradeOccurrence[], result: readonly UpgradeOccurrence[]): UpgradeOccurrence[]
/// ```
pub fn destination_only(
    _original_1: &[serde_json::Value],
    _destination_2: &[serde_json::Value],
    _result_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "destinationOnly")
}

/// ```typescript
/// callback_66_24(occurrence)
/// ```
pub fn destination_only_callback_66_24(
    _occurrence_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_24")
}
