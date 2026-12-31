//! Scaffold for `src/agent-hooks/index.ts`.

const SOURCE: &str = "src/agent-hooks/index.ts";

/// ```typescript
/// findingsForEdit(findings: readonly Finding[], edit: HookEdit): Finding[]
/// ```
pub fn findings_for_edit(
    _findings_1: &[crate::types::Finding],
    _edit_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "findingsForEdit")
}

/// ```typescript
/// callback_10_13(finding)
/// ```
pub fn findings_for_edit_callback_10_13(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_13")
}

/// ```typescript
/// callback_12_7(a, b)
/// ```
pub fn findings_for_edit_callback_12_7(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_7")
}
