//! Scaffold for `src/workflow-version-consistency/compare.ts`.

const SOURCE: &str = "src/workflow-version-consistency/compare.ts";

/// ```typescript
/// fromReview(group: ReviewedUpgrade, entry: UpgradeEvidence): WorkflowDivergence | undefined
/// ```
pub fn from_review(
    _group_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fromReview")
}

/// ```typescript
/// inScope(input: readonly UpgradeOccurrence[]): Map<string, UpgradeOccurrence[]>
/// ```
pub fn in_scope(_input_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inScope")
}

/// ```typescript
/// introduced(base: readonly UpgradeOccurrence[], head: readonly UpgradeOccurrence[]): WorkflowDivergence[]
/// ```
pub fn introduced(
    _base_1: &[serde_json::Value],
    _head_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "introduced")
}

/// ```typescript
/// callback_44_7(entry)
/// ```
pub fn introduced_callback_44_7(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_7")
}

/// ```typescript
/// callback_50_34(entry)
/// ```
pub fn introduced_callback_50_34(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_34")
}

/// ```typescript
/// callback_51_37(entry)
/// ```
pub fn introduced_callback_51_37(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_37")
}

/// ```typescript
/// compareWorkflowVersions(base: readonly UpgradeOccurrence[], head: readonly UpgradeOccurrence[], upgrades: readonly ReviewedUpgrade[]): WorkflowDivergence[]
/// ```
pub fn compare_workflow_versions(
    _base_1: &[serde_json::Value],
    _head_2: &[serde_json::Value],
    _upgrades_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "compareWorkflowVersions")
}

/// ```typescript
/// callback_71_35(group)
/// ```
pub fn compare_workflow_versions_callback_71_35(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_35")
}

/// ```typescript
/// callback_73_56({ occurrence })
/// ```
pub fn compare_workflow_versions_callback_73_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_56")
}

/// ```typescript
/// callback_74_35(group)
/// ```
pub fn compare_workflow_versions_callback_74_35(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_35")
}

/// ```typescript
/// callback_75_37(group)
/// ```
pub fn compare_workflow_versions_callback_75_37(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_37")
}

/// ```typescript
/// callback_75_71(entry)
/// ```
pub fn compare_workflow_versions_callback_75_37_callback_75_71(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_71")
}
