//! Scaffold for `src/forecast-tool/remote/body.ts`.

const SOURCE: &str = "src/forecast-tool/remote/body.ts";

/// ```typescript
/// readBounded(response: Response, limit: number, label: string): Promise<Uint8Array<ArrayBuffer>>
/// ```
pub fn read_bounded(
    _response_1: &serde_json::Value,
    _limit_2: f64,
    _label_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBounded")
}

/// ```typescript
/// tooLarge()
/// ```
pub fn read_bounded_too_large() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "tooLarge")
}

/// ```typescript
/// callback_20_33()
/// ```
pub fn read_bounded_callback_20_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_33")
}

/// ```typescript
/// gitBlobSha(bytes: Uint8Array): Promise<string>
/// ```
pub fn git_blob_sha(_bytes_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "gitBlobSha")
}

/// ```typescript
/// callback_42_45(byte)
/// ```
pub fn git_blob_sha_callback_42_45(
    _byte_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_45")
}
