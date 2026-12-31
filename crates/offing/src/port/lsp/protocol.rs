//! Scaffold for `src/lsp/protocol.ts`.

const SOURCE: &str = "src/lsp/protocol.ts";

/// ```typescript
/// new(readonly code: number, message: string)
/// ```
pub fn rpc_error_new(_code_1: f64, _message_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// writeFramedMessage(output: NodeJS.WritableStream, message: unknown): void
/// ```
pub fn write_framed_message(
    _output_1: &serde_json::Value,
    _message_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeFramedMessage")
}

/// ```typescript
/// readFramedMessages(input: NodeJS.ReadableStream, onMessage: (message: JsonObject) => void, onError: (error: Error) => void = () => {}): void
/// ```
pub fn read_framed_messages(
    _input_1: &serde_json::Value,
    _on_message_2: &serde_json::Value,
    _on_error_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readFramedMessages")
}

/// ```typescript
/// callback_45_37()
/// ```
pub fn read_framed_messages_callback_45_37() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_37")
}

/// ```typescript
/// callback_48_20(chunk: Buffer | string)
/// ```
pub fn read_framed_messages_callback_48_20(
    _chunk_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_20")
}

/// ```typescript
/// errorMessage(error: unknown): string
/// ```
pub fn error_message(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "errorMessage")
}

/// ```typescript
/// isString(value: unknown): value is string
/// ```
pub fn is_string(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isString")
}

/// ```typescript
/// stringField(object: JsonObject | undefined, key: string): string | undefined
/// ```
pub fn string_field(
    _object_1: Option<&serde_json::Value>,
    _key_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stringField")
}

/// ```typescript
/// isJsonObject(value: unknown): value is JsonObject
/// ```
pub fn is_json_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isJsonObject")
}

/// ```typescript
/// asObject(value: unknown): JsonObject | undefined
/// ```
pub fn as_object(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asObject")
}

/// ```typescript
/// asPosition(value: JsonObject | undefined): LspPosition | undefined
/// ```
pub fn as_position(
    _value_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asPosition")
}

/// ```typescript
/// asRange(value: unknown): LspRange | undefined
/// ```
pub fn as_range(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asRange")
}
