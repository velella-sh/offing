//! Scaffold for `src/agent-hooks/json-edit.ts`.

const SOURCE: &str = "src/agent-hooks/json-edit.ts";

/// ```typescript
/// items(collection: Collection): Item[]
/// ```
pub fn items(_collection_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "items")
}

/// ```typescript
/// callback_18_37({ key, value })
/// ```
pub fn items_callback_18_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_37")
}

/// ```typescript
/// callback_24_35(node)
/// ```
pub fn items_callback_24_35(_node_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_35")
}

/// ```typescript
/// field(collection: Collection, key: string): Item | undefined
/// ```
pub fn field(
    _collection_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "field")
}

/// ```typescript
/// callback_31_38(item)
/// ```
pub fn field_callback_31_38(_item_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_38")
}

/// ```typescript
/// callback_32_33({ node })
/// ```
pub fn field_callback_32_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_33")
}

/// ```typescript
/// tree(text: string): Collection
/// ```
pub fn tree(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "tree")
}

/// ```typescript
/// append(text: string, parent: Collection, fragment: string): string
/// ```
pub fn append(
    _text_1: &str,
    _parent_2: &serde_json::Value,
    _fragment_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "append")
}

/// ```typescript
/// omit(text: string, parent: Collection, item: Item): string
/// ```
pub fn omit(
    _text_1: &str,
    _parent_2: &serde_json::Value,
    _item_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "omit")
}

/// ```typescript
/// callback_50_36({ start })
/// ```
pub fn omit_callback_50_36(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_36")
}

/// ```typescript
/// property(key: string, value: unknown): string
/// ```
pub fn property(_key_1: &str, _value_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "property")
}

/// ```typescript
/// eventValue(spec: HookJson): ObjectValue
/// ```
pub fn event_value(_spec_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "eventValue")
}

/// ```typescript
/// eventCollection(root: Collection, spec: HookJson): Collection | undefined
/// ```
pub fn event_collection(
    _root_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "eventCollection")
}

/// ```typescript
/// insertEntry(text: string, spec: HookJson): string
/// ```
pub fn insert_entry(_text_1: &str, _spec_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "insertEntry")
}

/// ```typescript
/// insertHook(text: string, spec: HookJson): string
/// ```
pub fn insert_hook(_text_1: &str, _spec_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "insertHook")
}

/// ```typescript
/// matches(text: string, item: Item, entry: ObjectValue): boolean
/// ```
pub fn matches(
    _text_1: &str,
    _item_2: &serde_json::Value,
    _entry_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// removeEntry(text: string, spec: HookJson): string
/// ```
pub fn remove_entry(_text_1: &str, _spec_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "removeEntry")
}

/// ```typescript
/// callback_121_40(item)
/// ```
pub fn remove_entry_callback_121_40(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_40")
}

/// ```typescript
/// removeHook(text: string, spec: HookJson): string
/// ```
pub fn remove_hook(_text_1: &str, _spec_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "removeHook")
}
