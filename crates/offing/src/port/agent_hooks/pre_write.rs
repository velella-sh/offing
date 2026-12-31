//! Scaffold for `src/agent-hooks/pre-write.ts`.

const SOURCE: &str = "src/agent-hooks/pre-write.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// record(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// inside(root: string, target: string): boolean
/// ```
pub fn inside(_root_1: &str, _target_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "inside")
}

/// ```typescript
/// targetPath(root: string, file: unknown): Promise<string | undefined>
/// ```
pub fn target_path(
    _root_1: &str,
    _file_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "targetPath")
}

/// ```typescript
/// callback_33_47(error: NodeJS.ErrnoException)
/// ```
pub fn target_path_callback_33_47(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_47")
}

/// ```typescript
/// originalContent(path: string): Promise<string | undefined>
/// ```
pub fn original_content(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "originalContent")
}

/// ```typescript
/// replaceAllWithinLimit(text: string, old: string, replacement: string, first: number): string | undefined
/// ```
pub fn replace_all_within_limit(
    _text_1: &str,
    _old_2: &str,
    _replacement_3: &str,
    _first_4: f64,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "replaceAllWithinLimit")
}

/// ```typescript
/// callback_66_31()
/// ```
pub fn replace_all_within_limit_callback_66_31() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_31")
}

/// ```typescript
/// previewEdit(original: string, input: Record<string, unknown>): string | undefined
/// ```
pub fn preview_edit(
    _original_1: &str,
    _input_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "previewEdit")
}

/// ```typescript
/// patchFiles(root: string, command: string): Promise<PendingFile[]>
/// ```
pub fn patch_files(_root_1: &str, _command_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "patchFiles")
}

/// ```typescript
/// callback_100_75()
/// ```
pub fn patch_files_callback_100_75() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_75")
}

/// ```typescript
/// pendingFiles(root: string, host: string, tool: unknown, input: Record<string, unknown>): Promise<PendingFile[]>
/// ```
pub fn pending_files(
    _root_1: &str,
    _host_2: &str,
    _tool_3: &serde_json::Value,
    _input_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pendingFiles")
}

/// ```typescript
/// proposedFindings(host: string, payload: unknown, env: NodeJS.ProcessEnv, gate: AgentGuardGate, observe?: (root: string, findings: readonly Finding[]) => void): Promise<Finding[]>
/// ```
pub fn proposed_findings(
    _host_1: &str,
    _payload_2: &serde_json::Value,
    _env_3: &serde_json::Value,
    _gate_4: &serde_json::Value,
    _observe_5: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "proposedFindings")
}

/// ```typescript
/// preWriteResponse(host: string, payload: unknown, env: NodeJS.ProcessEnv, gate: AgentGuardGate, observe?: (root: string, findings: readonly Finding[]) => void): Promise<HookResponse>
/// ```
pub fn pre_write_response(
    _host_1: &str,
    _payload_2: &serde_json::Value,
    _env_3: &serde_json::Value,
    _gate_4: &serde_json::Value,
    _observe_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "preWriteResponse")
}
