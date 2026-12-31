//! Scaffold for `src/check-snippet.ts`.

const SOURCE: &str = "src/check-snippet.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn snippet_input_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// snippetInputProblem(path: string, content: string): string | undefined
/// ```
pub fn snippet_input_problem(_path_1: &str, _content_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "snippetInputProblem")
}

/// ```typescript
/// describeFindings(findings: readonly Finding[], content: string): SnippetFinding[]
/// ```
pub fn describe_findings(
    _findings_1: &[crate::types::Finding],
    _content_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "describeFindings")
}

/// ```typescript
/// callback_71_37(finding)
/// ```
pub fn describe_findings_callback_71_37(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_37")
}

/// ```typescript
/// checkSnippet(input: SnippetInput, options: { scan?: typeof scanRepository } = {}): Promise<SnippetCheck>
/// ```
pub fn check_snippet(
    _input_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkSnippet")
}
