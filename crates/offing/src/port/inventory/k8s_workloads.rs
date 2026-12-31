//! Scaffold for `src/inventory/k8s-workloads.ts`.

const SOURCE: &str = "src/inventory/k8s-workloads.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// listItems(document: unknown): Record<string, unknown>[] | undefined
/// ```
pub fn list_items(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "listItems")
}

/// ```typescript
/// pointer(segments: readonly (string | number)[]): string
/// ```
pub fn pointer(_segments_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pointer")
}

/// ```typescript
/// callback_67_23(segment)
/// ```
pub fn pointer_callback_67_23(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_23")
}

/// ```typescript
/// resourceOf(metadata: Record<string, unknown>, kind: string): string | undefined
/// ```
pub fn resource_of(
    _metadata_1: &serde_json::Value,
    _kind_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resourceOf")
}

/// ```typescript
/// apiVersionItem(item: Record<string, unknown>, file: string, index: number, resource: string): InventoryItem | undefined
/// ```
pub fn api_version_item(
    _item_1: &serde_json::Value,
    _file_2: &str,
    _index_3: f64,
    _resource_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "apiVersionItem")
}

/// ```typescript
/// imageVersion(tag: string | undefined): string | undefined
/// ```
pub fn image_version(_tag_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "imageVersion")
}

/// ```typescript
/// dockerPurl(repository: string): string
/// ```
pub fn docker_purl(_repository_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "dockerPurl")
}

/// ```typescript
/// podSpec(item: Record<string, unknown>, path: readonly string[]): Record<string, unknown> | undefined
/// ```
pub fn pod_spec(
    _item_1: &serde_json::Value,
    _path_2: &[String],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "podSpec")
}

/// ```typescript
/// imageReferences(spec: Record<string, unknown>, base: readonly (string | number)[]): ImageReference[]
/// ```
pub fn image_references(
    _spec_1: &serde_json::Value,
    _base_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "imageReferences")
}

/// ```typescript
/// callback_135_24(container, index)
/// ```
pub fn image_references_callback_135_24(
    _container_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_24")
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

/// ```typescript
/// callback_153_18(item, index)
/// ```
pub fn items_callback_153_18(
    _item_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_18")
}
