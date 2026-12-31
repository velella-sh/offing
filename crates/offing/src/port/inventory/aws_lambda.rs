//! Scaffold for `src/inventory/aws-lambda.ts`.

const SOURCE: &str = "src/inventory/aws-lambda.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// isPage(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_page(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPage")
}

/// ```typescript
/// callback_24_27(entry)
/// ```
pub fn is_page_callback_24_27(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_27")
}

/// ```typescript
/// pages(document: unknown): Array<{ page: Record<string, unknown>; prefix: string }>
/// ```
pub fn pages(_document_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pages")
}

/// ```typescript
/// callback_32_25(page, index)
/// ```
pub fn pages_callback_32_25(
    _page_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_25")
}

/// ```typescript
/// detect(document: unknown): boolean
/// ```
pub fn detect(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "detect")
}

/// ```typescript
/// items(document: unknown, file: string): InventoryItem[]
/// ```
pub fn items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "items")
}

/// ```typescript
/// callback_48_45(entry, index)
/// ```
pub fn items_callback_48_45(
    _entry_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_45")
}
