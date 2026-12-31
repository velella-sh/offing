//! Scaffold for `src/inventory/azure.ts`.

const SOURCE: &str = "src/inventory/azure.ts";

/// ```typescript
/// isObject(value: unknown): value is JsonObject
/// ```
pub fn is_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObject")
}

/// ```typescript
/// string(value: unknown): string | undefined
/// ```
pub fn string(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "string")
}

/// ```typescript
/// resourceList(document: unknown): JsonObject[] | undefined
/// ```
pub fn resource_list(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "resourceList")
}

/// ```typescript
/// siteConfigOf(entry: JsonObject): JsonObject | undefined
/// ```
pub fn site_config_of(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "siteConfigOf")
}

/// ```typescript
/// isComparableVersion(version: string): boolean
/// ```
pub fn is_comparable_version(_version_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComparableVersion")
}

/// ```typescript
/// stackReference(config: JsonObject): { field: string; value: string } | undefined
/// ```
pub fn stack_reference(
    _config_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "stackReference")
}

/// ```typescript
/// declaredStack(config: JsonObject): { field: string; stack: string; version: string } | undefined
/// ```
pub fn declared_stack(
    _config_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "declaredStack")
}

/// ```typescript
/// runtimeVersion(config: JsonObject): string | undefined
/// ```
pub fn runtime_version(_config_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "runtimeVersion")
}

/// ```typescript
/// isFunctionApp(kind: string): boolean
/// ```
pub fn is_function_app(_kind_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFunctionApp")
}

/// ```typescript
/// isAppServiceSite(document: unknown): boolean
/// ```
pub fn is_app_service_site(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAppServiceSite")
}

/// ```typescript
/// callback_115_18(entry)
/// ```
pub fn is_app_service_site_callback_115_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_18")
}

/// ```typescript
/// aksVersions(entry: JsonObject): { pointerSuffix: string; version: string | undefined }[]
/// ```
pub fn aks_versions(_entry_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "aksVersions")
}

/// ```typescript
/// callback_132_18(pool, index)
/// ```
pub fn aks_versions_callback_132_18(
    _pool_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_18")
}

/// ```typescript
/// isAks(document: unknown): boolean
/// ```
pub fn is_aks(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAks")
}

/// ```typescript
/// callback_144_7(entry)
/// ```
pub fn is_aks_callback_144_7(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_7")
}

/// ```typescript
/// callback_144_78(field)
/// ```
pub fn is_aks_callback_144_7_callback_144_78(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_78")
}

/// ```typescript
/// siteItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn site_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "siteItems")
}

/// ```typescript
/// aksItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn aks_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "aksItems")
}

/// ```typescript
/// detect(document)
/// ```
pub fn detect(_document_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detect")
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
