//! Scaffold for `src/agent-hooks/cline.ts`.

const SOURCE: &str = "src/agent-hooks/cline.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// editCall(event: Record<string, unknown>): Record<string, unknown> | undefined
/// ```
pub fn edit_call(_event_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "editCall")
}

/// ```typescript
/// editedFilePath(parameters: Record<string, unknown>): string | undefined
/// ```
pub fn edited_file_path(_parameters_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "editedFilePath")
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
/// parseClinePayload(payload: unknown, env: NodeJS.ProcessEnv): HookEdit | undefined
/// ```
pub fn parse_cline_payload(
    _payload_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseClinePayload")
}

/// ```typescript
/// callback_75_35(root): root is string
/// ```
pub fn parse_cline_payload_callback_75_35(_root_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_75_35")
}

/// ```typescript
/// findingLines(finding: Finding, index: number): string[]
/// ```
pub fn finding_lines(
    _finding_1: &crate::types::Finding,
    _index_2: f64,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findingLines")
}

/// ```typescript
/// clineFeedbackText(findings: readonly Finding[]): string
/// ```
pub fn cline_feedback_text(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "clineFeedbackText")
}

/// ```typescript
/// clineResponse(findings: readonly Finding[]): HookResponse
/// ```
pub fn cline_response(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "clineResponse")
}
