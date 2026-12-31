//! Scaffold for `src/forecast-tool/references.ts`.

const SOURCE: &str = "src/forecast-tool/references.ts";

/// ```typescript
/// reference(identity: string, version: string | undefined, path: string, line?: number): Reference
/// ```
pub fn reference(
    _identity_1: &str,
    _version_2: Option<&str>,
    _path_3: &str,
    _line_4: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reference")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// record(value: unknown): Record<string, unknown>
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "record")
}
