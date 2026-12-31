//! Scaffold for `src/github-api-values.ts`.

const SOURCE: &str = "src/github-api-values.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// record(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// positiveInteger(value: unknown): value is number
/// ```
pub fn positive_integer(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "positiveInteger")
}
