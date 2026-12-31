//! Scaffold for `src/inventory/os-release.ts`.

const SOURCE: &str = "src/inventory/os-release.ts";

/// ```typescript
/// unquote(value: string): string
/// ```
pub fn unquote(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unquote")
}

/// ```typescript
/// readValues(lines: readonly string[], firstLine: number): Map<string, OsReleaseValue>
/// ```
pub fn read_values(
    _lines_1: &[String],
    _first_line_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readValues")
}

/// ```typescript
/// callback_32_17(text, index)
/// ```
pub fn read_values_callback_32_17(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_17")
}

/// ```typescript
/// parseOsReleaseDocument(text: string): OsReleaseBlock[]
/// ```
pub fn parse_os_release_document(_text_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseOsReleaseDocument")
}

/// ```typescript
/// callback_43_33(line, index)
/// ```
pub fn parse_os_release_document_callback_43_33(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_33")
}

/// ```typescript
/// callback_51_22(header, position)
/// ```
pub fn parse_os_release_document_callback_51_22(
    _header_1: &serde_json::Value,
    _position_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_22")
}

/// ```typescript
/// distributionOf(block: OsReleaseBlock): string | undefined
/// ```
pub fn distribution_of(_block_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "distributionOf")
}

/// ```typescript
/// configuredRelease(block: OsReleaseBlock): OsReleaseValue | undefined
/// ```
pub fn configured_release(
    _block_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "configuredRelease")
}

/// ```typescript
/// releaseOf(block: OsReleaseBlock): OsReleaseValue | undefined
/// ```
pub fn release_of(_block_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "releaseOf")
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(_document_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detect")
}

/// ```typescript
/// callback_86_7(block)
/// ```
pub fn detect_callback_86_7(_block_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_7")
}

/// ```typescript
/// items(document, file)
/// ```
pub fn items(
    _document_1: &serde_json::Value,
    _file_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "items")
}
