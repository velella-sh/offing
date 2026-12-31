//! Scaffold for `src/merge-result-review/review.ts`.

const SOURCE: &str = "src/merge-result-review/review.ts";

/// ```typescript
/// reviewMergeResult(verified: VerifiedResult, read: ReadOccurrences)
/// ```
pub fn review_merge_result(
    _verified_1: &serde_json::Value,
    _read_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewMergeResult")
}
