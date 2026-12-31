//! Scaffold for `src/patch-review/input.ts`.

const SOURCE: &str = "src/patch-review/input.ts";

/// ```typescript
/// new(readonly status: "unsupported" | "conflict", message: string)
/// ```
pub fn patch_review_error_new(
    _status_1: &str,
    _message_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// validatePatch(bytes: Buffer): void
/// ```
pub fn validate_patch(_bytes_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validatePatch")
}

/// ```typescript
/// readPatch(file: string | undefined): Promise<Buffer>
/// ```
pub fn read_patch(_file_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readPatch")
}
