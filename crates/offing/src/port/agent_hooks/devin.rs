//! Scaffold for `src/agent-hooks/devin.ts`.

const SOURCE: &str = "src/agent-hooks/devin.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// insideRoot(root: string, names: readonly string[]): string[]
/// ```
pub fn inside_root(_root_1: &str, _names_2: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "insideRoot")
}

/// ```typescript
/// editedPaths(toolName: string, input: Record<string, unknown>): string[]
/// ```
pub fn edited_paths(
    _tool_name_1: &str,
    _input_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "editedPaths")
}

/// ```typescript
/// parseDevinPayload(payload: unknown, env: NodeJS.ProcessEnv): HookEdit | undefined
/// ```
pub fn parse_devin_payload(
    _payload_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseDevinPayload")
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
/// devinFeedbackText(findings: readonly Finding[]): string
/// ```
pub fn devin_feedback_text(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "devinFeedbackText")
}

/// ```typescript
/// devinResponse(findings: readonly Finding[]): HookResponse
/// ```
pub fn devin_response(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "devinResponse")
}
