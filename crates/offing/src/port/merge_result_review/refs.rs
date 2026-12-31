//! Scaffold for `src/merge-result-review/refs.ts`.

const SOURCE: &str = "src/merge-result-review/refs.ts";

/// ```typescript
/// immutableCommit(value: unknown): value is string
/// ```
pub fn immutable_commit(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "immutableCommit")
}

/// ```typescript
/// mergeEventRefs(event: "pull_request" | "pull_request_target" | "merge_group", payload: unknown, options: { comparisonBase?: string; result?: string } = {}): MergeRefs
/// ```
pub fn merge_event_refs(
    _event_1: &str,
    _payload_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeEventRefs")
}
