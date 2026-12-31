//! Scaffold for `src/mcp/output-schema.ts`.

const SOURCE: &str = "src/mcp/output-schema.ts";

/// ```typescript
/// readSchema(file: string): JsonObject
/// ```
pub fn read_schema(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readSchema")
}

/// ```typescript
/// resolvePointer(document: JsonObject, pointer: string): unknown
/// ```
pub fn resolve_pointer(
    _document_1: &serde_json::Value,
    _pointer_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolvePointer")
}

/// ```typescript
/// callback_18_10(part)
/// ```
pub fn resolve_pointer_callback_18_10(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_10")
}

/// ```typescript
/// callback_19_22(node, key)
/// ```
pub fn resolve_pointer_callback_19_22(
    _node_1: &serde_json::Value,
    _key_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_22")
}

/// ```typescript
/// inlineSchemaReferences(node: unknown, file: string): unknown
/// ```
pub fn inline_schema_references(
    _node_1: &serde_json::Value,
    _file_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inlineSchemaReferences")
}

/// ```typescript
/// callback_28_44(item)
/// ```
pub fn inline_schema_references_callback_28_44(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_44")
}

/// ```typescript
/// callback_41_56([key, value])
/// ```
pub fn inline_schema_references_callback_41_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_56")
}

/// ```typescript
/// toolOutputSchema(tool: McpToolName): JsonObject
/// ```
pub fn tool_output_schema(_tool_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toolOutputSchema")
}
