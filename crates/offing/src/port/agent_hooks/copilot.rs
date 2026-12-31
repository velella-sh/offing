//! Scaffold for `src/agent-hooks/copilot.ts`.

const SOURCE: &str = "src/agent-hooks/copilot.ts";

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
/// toolArguments(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn tool_arguments(
    _value_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "toolArguments")
}

/// ```typescript
/// editedFilePath(args: Record<string, unknown> | undefined): string | undefined
/// ```
pub fn edited_file_path(_args_1: Option<&serde_json::Value>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "editedFilePath")
}

/// ```typescript
/// parseCopilotPayload(payload: unknown): HookEdit | undefined
/// ```
pub fn parse_copilot_payload(
    _payload_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseCopilotPayload")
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
/// copilotFeedbackText(findings: readonly Finding[]): string
/// ```
pub fn copilot_feedback_text(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "copilotFeedbackText")
}

/// ```typescript
/// copilotResponse(findings: readonly Finding[]): HookResponse
/// ```
pub fn copilot_response(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "copilotResponse")
}
