//! Scaffold for `src/agent-hooks/claude-code.ts`.

const SOURCE: &str = "src/agent-hooks/claude-code.ts";

/// ```typescript
/// record(value: unknown): Record<string, unknown> | undefined
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// parseClaudeCodePayload(payload: unknown, env: NodeJS.ProcessEnv): HookEdit | undefined
/// ```
pub fn parse_claude_code_payload(
    _payload_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseClaudeCodePayload")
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
/// claudeCodeFeedback(findings: readonly Finding[]): HookResponse
/// ```
pub fn claude_code_feedback(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "claudeCodeFeedback")
}
