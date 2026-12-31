//! Scaffold for `src/patch-review/compare.ts`.

const SOURCE: &str = "src/patch-review/compare.ts";

/// ```typescript
/// comparePatchFindings(before: readonly Finding[], after: readonly Finding[], moved: ReadonlyMap<string, string>)
/// ```
pub fn compare_patch_findings(
    _before_1: &[crate::types::Finding],
    _after_2: &[crate::types::Finding],
    _moved_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "comparePatchFindings")
}

/// ```typescript
/// callback_10_33(finding)
/// ```
pub fn compare_patch_findings_callback_10_33(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_33")
}

/// ```typescript
/// callback_13_40(usage)
/// ```
pub fn compare_patch_findings_callback_10_33_callback_13_40(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_40")
}

/// ```typescript
/// callback_17_32(usage, index)
/// ```
pub fn compare_patch_findings_callback_10_33_callback_17_32(
    _usage_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_32")
}

/// ```typescript
/// callback_28_47(finding)
/// ```
pub fn compare_patch_findings_callback_28_47(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_47")
}
