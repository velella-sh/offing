//! Scaffold for `src/detectors/ci-images/reference.ts`.

const SOURCE: &str = "src/detectors/ci-images/reference.ts";

/// ```typescript
/// classifyReferences(references: readonly CiReference[]): CiParseResult
/// ```
pub fn classify_references(
    _references_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyReferences")
}

/// ```typescript
/// callback_19_48(left, right)
/// ```
pub fn classify_references_callback_19_48(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_48")
}
