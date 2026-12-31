//! Scaffold for `src/agent-hooks/codex.ts`.

const SOURCE: &str = "src/agent-hooks/codex.ts";

/// ```typescript
/// record(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// patchFileNames(command: string): string[]
/// ```
pub fn patch_file_names(_command_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "patchFileNames")
}

/// ```typescript
/// insideRoot(root: string, names: readonly string[]): string[]
/// ```
pub fn inside_root(_root_1: &str, _names_2: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "insideRoot")
}

/// ```typescript
/// parseCodexPayload(payload: unknown, env: NodeJS.ProcessEnv): HookEdit | undefined
/// ```
pub fn parse_codex_payload(
    _payload_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseCodexPayload")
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
/// codexFeedbackText(findings: readonly Finding[]): string
/// ```
pub fn codex_feedback_text(_findings_1: &[crate::types::Finding]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "codexFeedbackText")
}

/// ```typescript
/// codexResponse(findings: readonly Finding[]): HookResponse
/// ```
pub fn codex_response(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "codexResponse")
}
