//! Scaffold for `src/inventory/gcp.ts`.

const SOURCE: &str = "src/inventory/gcp.ts";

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
/// shortName(path: string): string
/// ```
pub fn short_name(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "shortName")
}

/// ```typescript
/// buildConfigRuntime(entry: JsonObject): string | undefined
/// ```
pub fn build_config_runtime(_entry_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "buildConfigRuntime")
}

/// ```typescript
/// containersOf(entry: JsonObject): JsonObject[] | undefined
/// ```
pub fn containers_of(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "containersOf")
}

/// ```typescript
/// isFunctions(document: unknown): boolean
/// ```
pub fn is_functions(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFunctions")
}

/// ```typescript
/// callback_62_18(entry)
/// ```
pub fn is_functions_callback_62_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_18")
}

/// ```typescript
/// isAppEngine(document: unknown): boolean
/// ```
pub fn is_app_engine(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAppEngine")
}

/// ```typescript
/// callback_77_18(entry)
/// ```
pub fn is_app_engine_callback_77_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_18")
}

/// ```typescript
/// isGke(document: unknown): boolean
/// ```
pub fn is_gke(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isGke")
}

/// ```typescript
/// callback_89_7(entry)
/// ```
pub fn is_gke_callback_89_7(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_7")
}

/// ```typescript
/// isCloudRun(document: unknown): boolean
/// ```
pub fn is_cloud_run(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCloudRun")
}

/// ```typescript
/// callback_98_18(entry)
/// ```
pub fn is_cloud_run_callback_98_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_18")
}

/// ```typescript
/// functionsItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn functions_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "functionsItems")
}

/// ```typescript
/// appEngineItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn app_engine_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "appEngineItems")
}

/// ```typescript
/// isComparableVersion(version: string): boolean
/// ```
pub fn is_comparable_version(_version_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComparableVersion")
}

/// ```typescript
/// gkeItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn gke_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "gkeItems")
}

/// ```typescript
/// publicBaseImage(reference: string): { name: string; version: string } | undefined
/// ```
pub fn public_base_image(_reference_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "publicBaseImage")
}

/// ```typescript
/// cloudRunItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn cloud_run_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "cloudRunItems")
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
