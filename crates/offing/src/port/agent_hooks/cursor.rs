//! Scaffold for `src/agent-hooks/cursor.ts`.

const SOURCE: &str = "src/agent-hooks/cursor.ts";

/// ```typescript
/// record(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// workspaceRoot(filePath: string, roots: readonly string[], env: NodeJS.ProcessEnv): string | undefined
/// ```
pub fn workspace_root(
    _file_path_1: &str,
    _roots_2: &[String],
    _env_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "workspaceRoot")
}

/// ```typescript
/// parseCursorPayload(payload: unknown, env: NodeJS.ProcessEnv): HookEdit | undefined
/// ```
pub fn parse_cursor_payload(
    _payload_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseCursorPayload")
}

/// ```typescript
/// callback_45_36(root): root is string
/// ```
pub fn parse_cursor_payload_callback_45_36(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_45_36")
}

/// ```typescript
/// findingLines(finding: Finding & FixHint, index: number): string[]
/// ```
pub fn finding_lines(
    _finding_1: &serde_json::Value,
    _index_2: f64,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findingLines")
}

/// ```typescript
/// cursorAuditText(findings: readonly Finding[]): string
/// ```
pub fn cursor_audit_text(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cursorAuditText")
}

/// ```typescript
/// cursorResponse(findings: readonly Finding[]): HookResponse
/// ```
pub fn cursor_response(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cursorResponse")
}
