//! Scaffold for `src/inventory/k8s-cluster.ts`.

const SOURCE: &str = "src/inventory/k8s-cluster.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// releaseVersion(value: string): string | undefined
/// ```
pub fn release_version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "releaseVersion")
}

/// ```typescript
/// osImageVersion(image: string): string | undefined
/// ```
pub fn os_image_version(_image_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "osImageVersion")
}

/// ```typescript
/// runtimeVersion(runtime: string): string | undefined
/// ```
pub fn runtime_version(_runtime_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "runtimeVersion")
}

/// ```typescript
/// versionExport(document: unknown): Record<string, unknown> | undefined
/// ```
pub fn version_export(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "versionExport")
}

/// ```typescript
/// nodeList(document: unknown): Record<string, unknown>[] | undefined
/// ```
pub fn node_list(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "nodeList")
}

/// ```typescript
/// pointer(segments: readonly (string | number)[]): string
/// ```
pub fn pointer(_segments_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pointer")
}

/// ```typescript
/// callback_106_23(segment)
/// ```
pub fn pointer_callback_106_23(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_23")
}

/// ```typescript
/// controlPlaneItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn control_plane_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "controlPlaneItems")
}

/// ```typescript
/// nodeItems(document: unknown, file: string): InventoryItem[]
/// ```
pub fn node_items(
    _document_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nodeItems")
}

/// ```typescript
/// callback_130_17(node, index)
/// ```
pub fn node_items_callback_130_17(
    _node_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_17")
}

/// ```typescript
/// nodeInfoItems(nodeInfo: Record<string, unknown>, name: string, index: number, file: string): InventoryItem[]
/// ```
pub fn node_info_items(
    _node_info_1: &serde_json::Value,
    _name_2: &str,
    _index_3: f64,
    _file_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nodeInfoItems")
}

/// ```typescript
/// callback_152_10(read)
/// ```
pub fn node_info_items_callback_152_10(
    _read_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_10")
}

/// ```typescript
/// callback_153_13(item): item is InventoryItem
/// ```
pub fn node_info_items_callback_153_13(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_153_13")
}

/// ```typescript
/// nodeItem(index: number, field: "kubeletVersion" | "osImage" | "containerRuntimeVersion", name: string, file: string, purl: string, version: string | undefined): InventoryItem
/// ```
pub fn node_item(
    _index_1: f64,
    _field_2: &str,
    _name_3: &str,
    _file_4: &str,
    _purl_5: &str,
    _version_6: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "nodeItem")
}

/// ```typescript
/// kubeletItem(nodeInfo, name, index, file)
/// ```
pub fn kubelet_item(
    _node_info_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _index_3: &serde_json::Value,
    _file_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "kubeletItem")
}

/// ```typescript
/// osImageItem(nodeInfo, name, index, file)
/// ```
pub fn os_image_item(
    _node_info_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _index_3: &serde_json::Value,
    _file_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "osImageItem")
}

/// ```typescript
/// callback_187_39([pattern])
/// ```
pub fn os_image_item_callback_187_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_187_39")
}

/// ```typescript
/// runtimeItem(nodeInfo, name, index, file)
/// ```
pub fn runtime_item(
    _node_info_1: &serde_json::Value,
    _name_2: &serde_json::Value,
    _index_3: &serde_json::Value,
    _file_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeItem")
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
