//! Scaffold for `src/workflow-version-consistency/collect.ts`.

const SOURCE: &str = "src/workflow-version-consistency/collect.ts";

/// ```typescript
/// compositeOwners(files: readonly WorkflowSnapshot[]): Map<string, string[][]>
/// ```
pub fn composite_owners(_files_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compositeOwners")
}

/// ```typescript
/// callback_9_35({ path })
/// ```
pub fn composite_owners_callback_9_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_9_35")
}

/// ```typescript
/// callback_10_35(file)
/// ```
pub fn composite_owners_callback_10_35(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_35")
}

/// ```typescript
/// callback_12_39({ path })
/// ```
pub fn composite_owners_callback_12_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_39")
}

/// ```typescript
/// resolveOwners(occurrence: UpgradeOccurrence, lock: ActionsLockfile, owners: readonly string[][] | undefined): UpgradeOccurrence
/// ```
pub fn resolve_owners(
    _occurrence_1: &serde_json::Value,
    _lock_2: &serde_json::Value,
    _owners_3: Option<&[Vec<String>]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveOwners")
}

/// ```typescript
/// callback_38_33(via)
/// ```
pub fn resolve_owners_callback_38_33(
    _via_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_33")
}

/// ```typescript
/// callback_42_21({ effective, unresolved })
/// ```
pub fn resolve_owners_callback_42_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_21")
}

/// ```typescript
/// collectWorkflowRefs(files: readonly WorkflowSnapshot[], lock: ActionsLockfile): UpgradeOccurrence[]
/// ```
pub fn collect_workflow_refs(
    _files_1: &[serde_json::Value],
    _lock_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectWorkflowRefs")
}
