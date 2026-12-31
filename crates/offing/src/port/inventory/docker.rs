//! Scaffold for `src/inventory/docker.ts`.

const SOURCE: &str = "src/inventory/docker.ts";

/// ```typescript
/// isRecord(value: unknown): value is UnknownRecord
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// documentEntries(document: unknown): Entry[] | undefined
/// ```
pub fn document_entries(
    _document_1: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "documentEntries")
}

/// ```typescript
/// callback_39_25(value, index)
/// ```
pub fn document_entries_callback_39_25(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_25")
}

/// ```typescript
/// callback_44_12(line)
/// ```
pub fn document_entries_callback_44_12(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_12")
}

/// ```typescript
/// callback_45_15(line)
/// ```
pub fn document_entries_callback_45_15(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_15")
}

/// ```typescript
/// callback_56_23(value, index)
/// ```
pub fn document_entries_callback_56_23(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_23")
}

/// ```typescript
/// isInspectEntry(value: UnknownRecord): boolean
/// ```
pub fn is_inspect_entry(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isInspectEntry")
}

/// ```typescript
/// isComposeEntry(value: UnknownRecord): boolean
/// ```
pub fn is_compose_entry(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComposeEntry")
}

/// ```typescript
/// detect(document: unknown): boolean
/// ```
pub fn detect(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "detect")
}

/// ```typescript
/// callback_84_21(entry)
/// ```
pub fn detect_callback_84_21(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_21")
}

/// ```typescript
/// callback_84_78(entry)
/// ```
pub fn detect_callback_84_78(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_78")
}

/// ```typescript
/// imagePurl(image: ImageReference): string
/// ```
pub fn image_purl(_image_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "imagePurl")
}

/// ```typescript
/// parseImage(value: string): ParsedImage | undefined
/// ```
pub fn parse_image(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseImage")
}

/// ```typescript
/// toItem(file: string, pointer: string, resource: string, image: ParsedImage): InventoryItem
/// ```
pub fn to_item(
    _file_1: &str,
    _pointer_2: &str,
    _resource_3: &str,
    _image_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toItem")
}

/// ```typescript
/// containerName(value: UnknownRecord): string | undefined
/// ```
pub fn container_name(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "containerName")
}

/// ```typescript
/// inspectItems(entry: Entry, file: string): InventoryItem[]
/// ```
pub fn inspect_items(
    _entry_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "inspectItems")
}

/// ```typescript
/// composeItems(entry: Entry, file: string): InventoryItem[]
/// ```
pub fn compose_items(
    _entry_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "composeItems")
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
/// callback_173_21(entry)
/// ```
pub fn items_callback_173_21(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_21")
}

/// ```typescript
/// callback_174_28(entry)
/// ```
pub fn items_callback_174_28(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_174_28")
}

/// ```typescript
/// callback_175_21(entry)
/// ```
pub fn items_callback_175_21(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_21")
}

/// ```typescript
/// callback_176_28(entry)
/// ```
pub fn items_callback_176_28(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_28")
}
