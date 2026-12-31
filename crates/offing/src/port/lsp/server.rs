//! Scaffold for `src/lsp/server.ts`.

const SOURCE: &str = "src/lsp/server.ts";

/// ```typescript
/// new(options: LanguageServerOptions = {})
/// ```
pub fn offing_language_server_new(
    _options_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_66_36()
/// ```
pub fn offing_language_server_new_callback_66_36() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_36")
}

/// ```typescript
/// callback_67_32()
/// ```
pub fn offing_language_server_new_callback_67_32() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_32")
}

/// ```typescript
/// callback_68_34()
/// ```
pub fn offing_language_server_new_callback_68_34() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_34")
}

/// ```typescript
/// callback_72_30(root)
/// ```
pub fn offing_language_server_new_callback_72_30(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_30")
}

/// ```typescript
/// handleMessage(message: JsonObject): Promise<JsonObject | undefined>
/// ```
pub fn offing_language_server_handle_message(
    _message_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "handleMessage")
}

/// ```typescript
/// settled(): Promise<void>
/// ```
pub fn offing_language_server_settled() -> crate::StubResult<()> {
    crate::stub(SOURCE, "settled")
}

/// ```typescript
/// dispose(): Promise<void>
/// ```
pub fn offing_language_server_dispose() -> crate::StubResult<()> {
    crate::stub(SOURCE, "dispose")
}

/// ```typescript
/// buildHandlers(): Record<string, (params: unknown) => unknown>
/// ```
pub fn offing_language_server_build_handlers() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildHandlers")
}

/// ```typescript
/// initialize(params)
/// ```
pub fn offing_language_server_build_handlers_initialize(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initialize")
}

/// ```typescript
/// shutdown()
/// ```
pub fn offing_language_server_build_handlers_shutdown() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "shutdown")
}

/// ```typescript
/// exit()
/// ```
pub fn offing_language_server_build_handlers_exit() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exit")
}

/// ```typescript
/// "textDocument/didOpen"(params)
/// ```
pub fn offing_language_server_build_handlers_text_document_did_open(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"textDocument/didOpen\"")
}

/// ```typescript
/// "textDocument/didChange"(params)
/// ```
pub fn offing_language_server_build_handlers_text_document_did_change(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"textDocument/didChange\"")
}

/// ```typescript
/// "textDocument/didSave"(params)
/// ```
pub fn offing_language_server_build_handlers_text_document_did_save(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"textDocument/didSave\"")
}

/// ```typescript
/// "textDocument/didClose"(params)
/// ```
pub fn offing_language_server_build_handlers_text_document_did_close(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"textDocument/didClose\"")
}

/// ```typescript
/// "textDocument/hover"(params)
/// ```
pub fn offing_language_server_build_handlers_text_document_hover(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"textDocument/hover\"")
}

/// ```typescript
/// "textDocument/codeAction"(params)
/// ```
pub fn offing_language_server_build_handlers_text_document_code_action(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"textDocument/codeAction\"")
}

/// ```typescript
/// "workspace/executeCommand"(params)
/// ```
pub fn offing_language_server_build_handlers_workspace_execute_command(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"workspace/executeCommand\"")
}

/// ```typescript
/// callback_132_62()
/// ```
pub fn offing_language_server_build_handlers_callback_132_62()
-> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_62")
}

/// ```typescript
/// exitServer(): Promise<void>
/// ```
pub fn offing_language_server_exit_server() -> crate::StubResult<()> {
    crate::stub(SOURCE, "exitServer")
}

/// ```typescript
/// initialize(params: unknown): JsonObject
/// ```
pub fn offing_language_server_initialize(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initialize")
}

/// ```typescript
/// hover(params: unknown): JsonObject | null
/// ```
pub fn offing_language_server_hover(
    _params_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "hover")
}

/// ```typescript
/// codeAction(params: unknown): JsonObject[]
/// ```
pub fn offing_language_server_code_action(
    _params_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "codeAction")
}

/// ```typescript
/// executeCommand(params: unknown): null
/// ```
pub fn offing_language_server_execute_command(
    _params_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "executeCommand")
}

/// ```typescript
/// documentFrom(object: JsonObject | undefined): OpenDocument | undefined
/// ```
pub fn offing_language_server_document_from(
    _object_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "documentFrom")
}

/// ```typescript
/// supportsShowDocument(): boolean
/// ```
pub fn offing_language_server_supports_show_document() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "supportsShowDocument")
}

/// ```typescript
/// sendRequest(method: string, params: unknown): void
/// ```
pub fn offing_language_server_send_request(
    _method_1: &str,
    _params_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "sendRequest")
}

/// ```typescript
/// startLanguageServer(options: StartLanguageServerOptions = {}): OffingLanguageServer
/// ```
pub fn start_language_server(
    _options_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "startLanguageServer")
}

/// ```typescript
/// callback_230_31(message: string)
/// ```
pub fn start_language_server_callback_230_31(
    _message_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_230_31")
}

/// ```typescript
/// callback_231_35(message: JsonObject)
/// ```
pub fn start_language_server_callback_231_35(
    _message_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_35")
}

/// ```typescript
/// callback_237_28(code)
/// ```
pub fn start_language_server_callback_237_28(
    _code_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_237_28")
}

/// ```typescript
/// callback_242_5(message)
/// ```
pub fn start_language_server_callback_242_5(
    _message_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_242_5")
}

/// ```typescript
/// callback_243_47(response)
/// ```
pub fn start_language_server_callback_242_5_callback_243_47(
    _response_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_243_47")
}

/// ```typescript
/// callback_247_5(error)
/// ```
pub fn start_language_server_callback_247_5(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_247_5")
}

/// ```typescript
/// callback_249_19()
/// ```
pub fn start_language_server_callback_249_19() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_249_19")
}
