//! Scaffold for `src/ci-adoption/files.ts`.

const SOURCE: &str = "src/ci-adoption/files.ts";

/// ```typescript
/// isMissing(error: unknown): boolean
/// ```
pub fn is_missing(_error_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isMissing")
}

/// ```typescript
/// inspectPath(root: string, path: string, directories: boolean)
/// ```
pub fn inspect_path(
    _root_1: &str,
    _path_2: &str,
    _directories_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectPath")
}

/// ```typescript
/// callback_24_44(error: unknown)
/// ```
pub fn inspect_path_callback_24_44(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_44")
}

/// ```typescript
/// readAdoptionFile(root: string, path: string): Promise<string | null>
/// ```
pub fn read_adoption_file(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readAdoptionFile")
}

/// ```typescript
/// ensureParent(root: string, path: string): Promise<void>
/// ```
pub fn ensure_parent(_root_1: &str, _path_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "ensureParent")
}

/// ```typescript
/// callback_50_31(error: unknown)
/// ```
pub fn ensure_parent_callback_50_31(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_31")
}

/// ```typescript
/// writeWorkflowEdit(root: string, edit: WorkflowEdit): Promise<void>
/// ```
pub fn write_workflow_edit(_root_1: &str, _edit_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeWorkflowEdit")
}
