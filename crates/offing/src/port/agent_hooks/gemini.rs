//! Scaffold for `src/agent-hooks/gemini.ts`.

const SOURCE: &str = "src/agent-hooks/gemini.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// editedFilePath(event: Record<string, unknown>): string | undefined
/// ```
pub fn edited_file_path(_event_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "editedFilePath")
}

/// ```typescript
/// projectRoot(event: Record<string, unknown>, env: NodeJS.ProcessEnv): string | undefined
/// ```
pub fn project_root(
    _event_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "projectRoot")
}

/// ```typescript
/// parseGeminiPayload(payload: unknown, env: NodeJS.ProcessEnv): HookEdit | undefined
/// ```
pub fn parse_gemini_payload(
    _payload_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseGeminiPayload")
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
/// geminiFeedbackText(findings: readonly Finding[]): string
/// ```
pub fn gemini_feedback_text(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "geminiFeedbackText")
}

/// ```typescript
/// geminiResponse(findings: readonly Finding[]): HookResponse
/// ```
pub fn gemini_response(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "geminiResponse")
}
