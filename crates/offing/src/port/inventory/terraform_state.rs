//! Scaffold for `src/inventory/terraform-state.ts`.

const SOURCE: &str = "src/inventory/terraform-state.ts";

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
/// addressSuffix(address: string, type: string, name: string): string
/// ```
pub fn address_suffix(
    _address_1: &str,
    _ts_type_2: &str,
    _name_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "addressSuffix")
}

/// ```typescript
/// rawIndexSuffix(indexKey: unknown): string
/// ```
pub fn raw_index_suffix(_index_key_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rawIndexSuffix")
}

/// ```typescript
/// moduleInstances(module: JsonObject, base: string, instances: StateInstance[]): void
/// ```
pub fn module_instances(
    _module_1: &serde_json::Value,
    _base_2: &str,
    _instances_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "moduleInstances")
}

/// ```typescript
/// callback_87_23(entry, index)
/// ```
pub fn module_instances_callback_87_23(
    _entry_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_23")
}

/// ```typescript
/// callback_106_22(child, index)
/// ```
pub fn module_instances_callback_106_22(
    _child_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_22")
}

/// ```typescript
/// showJsonInstances(document: ShowJsonState): StateInstance[]
/// ```
pub fn show_json_instances(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "showJsonInstances")
}

/// ```typescript
/// rawStateInstances(document: RawState): StateInstance[]
/// ```
pub fn raw_state_instances(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rawStateInstances")
}

/// ```typescript
/// callback_130_30(entry, resourceIndex)
/// ```
pub fn raw_state_instances_callback_130_30(
    _entry_1: &serde_json::Value,
    _resource_index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_30")
}

/// ```typescript
/// callback_136_21(instance, instanceIndex)
/// ```
pub fn raw_state_instances_callback_130_30_callback_136_21(
    _instance_1: &serde_json::Value,
    _instance_index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_21")
}

/// ```typescript
/// item(file: string, pointer: string, resource: string, purl: string, version?: string): InventoryItem
/// ```
pub fn item(
    _file_1: &str,
    _pointer_2: &str,
    _resource_3: &str,
    _purl_4: &str,
    _version_5: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "item")
}

/// ```typescript
/// lambdaItems(instance: StateInstance, file: string): InventoryItem[]
/// ```
pub fn lambda_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lambdaItems")
}

/// ```typescript
/// engineItems(instance: StateInstance, file: string): InventoryItem[]
/// ```
pub fn engine_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "engineItems")
}

/// ```typescript
/// releaseItems(instance: StateInstance, file: string, field: string, purl: string): InventoryItem[]
/// ```
pub fn release_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
    _field_3: &str,
    _purl_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "releaseItems")
}

/// ```typescript
/// functionItems(instance: StateInstance, file: string): InventoryItem[]
/// ```
pub fn function_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "functionItems")
}

/// ```typescript
/// functionV2Items(instance: StateInstance, file: string): InventoryItem[]
/// ```
pub fn function_v2_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "functionV2Items")
}

/// ```typescript
/// azureStackItems(instance: StateInstance, file: string): InventoryItem[]
/// ```
pub fn azure_stack_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "azureStackItems")
}

/// ```typescript
/// instanceItems(instance: StateInstance, file: string): InventoryItem[]
/// ```
pub fn instance_items(
    _instance_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "instanceItems")
}

/// ```typescript
/// isShowJson(document: unknown): document is ShowJsonState
/// ```
pub fn is_show_json(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isShowJson")
}

/// ```typescript
/// isRawState(document: unknown): document is RawState
/// ```
pub fn is_raw_state(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRawState")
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
/// callback_273_74(instance)
/// ```
pub fn items_callback_273_74(
    _instance_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_74")
}

/// ```typescript
/// callback_274_74(instance)
/// ```
pub fn items_callback_274_74(
    _instance_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_274_74")
}
