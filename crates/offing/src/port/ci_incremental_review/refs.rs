//! Scaffold for `src/ci-incremental-review/refs.ts`.

const SOURCE: &str = "src/ci-incremental-review/refs.ts";

/// ```typescript
/// missingCommit(range: Range): "base" | "head" | undefined
/// ```
pub fn missing_commit(_range_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "missingCommit")
}

/// ```typescript
/// fetchCiRefs(root: string, event: EventRefs, options: FetchOptions, now = Date.now): FetchedRefs
/// ```
pub fn fetch_ci_refs(
    _root_1: &str,
    _event_2: &serde_json::Value,
    _options_3: &serde_json::Value,
    _now_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fetchCiRefs")
}
