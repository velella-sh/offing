//! Scaffold for `src/inventory/aws-eks.ts`.

const SOURCE: &str = "src/inventory/aws-eks.ts";

/// ```typescript
/// isObject(value: unknown): value is JsonObject
/// ```
pub fn is_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObject")
}

/// ```typescript
/// isText(value: unknown): value is string
/// ```
pub fn is_text(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isText")
}

/// ```typescript
/// wrapped(entry: JsonObject, key: string): JsonObject | undefined
/// ```
pub fn wrapped(
    _entry_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "wrapped")
}

/// ```typescript
/// releaseLine(value: unknown): string | undefined
/// ```
pub fn release_line(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "releaseLine")
}

/// ```typescript
/// isWrapper(entry: JsonObject): boolean
/// ```
pub fn is_wrapper(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWrapper")
}

/// ```typescript
/// wrappers(document: unknown): Wrapper[]
/// ```
pub fn wrappers(_document_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "wrappers")
}

/// ```typescript
/// callback_87_22(entry, index)
/// ```
pub fn wrappers_callback_87_22(
    _entry_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_22")
}

/// ```typescript
/// clusterClaims(cluster: JsonObject | undefined, prefix: string): Claim[]
/// ```
pub fn cluster_claims(
    _cluster_1: Option<&serde_json::Value>,
    _prefix_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "clusterClaims")
}

/// ```typescript
/// nodegroupClaims(nodegroup: JsonObject | undefined, prefix: string): Claim[]
/// ```
pub fn nodegroup_claims(
    _nodegroup_1: Option<&serde_json::Value>,
    _prefix_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nodegroupClaims")
}

/// ```typescript
/// claims(document: unknown): Claim[]
/// ```
pub fn claims(_document_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "claims")
}

/// ```typescript
/// callback_121_37({ entry, prefix })
/// ```
pub fn claims_callback_121_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_37")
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
/// callback_136_33(claim)
/// ```
pub fn items_callback_136_33(_claim_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_33")
}
