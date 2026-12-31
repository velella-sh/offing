//! Scaffold for `src/inventory/aws-rds.ts`.

const SOURCE: &str = "src/inventory/aws-rds.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// isObjectArray(value: unknown): value is Record<string, unknown>[]
/// ```
pub fn is_object_array(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObjectArray")
}

/// ```typescript
/// hasAwsShape(document: unknown): boolean
/// ```
pub fn has_aws_shape(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasAwsShape")
}

/// ```typescript
/// callback_42_25([key])
/// ```
pub fn has_aws_shape_callback_42_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_25")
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
/// callback_64_23(entry, index)
/// ```
pub fn items_callback_64_23(
    _entry_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_23")
}
