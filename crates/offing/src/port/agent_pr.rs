//! Scaffold for `src/agent-pr.ts`.

const SOURCE: &str = "src/agent-pr.ts";

/// ```typescript
/// cell(text: string): string
/// ```
pub fn cell(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cell")
}

/// ```typescript
/// normalizeLogin(login: string): string
/// ```
pub fn normalize_login(_login_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizeLogin")
}

/// ```typescript
/// parseAgentAuthors(value: string | undefined): ReadonlySet<string>
/// ```
pub fn parse_agent_authors(_value_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAgentAuthors")
}

/// ```typescript
/// callback_47_15(login)
/// ```
pub fn parse_agent_authors_callback_47_15(
    _login_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_15")
}

/// ```typescript
/// matchesAgentAuthor(login: string | undefined, authors: ReadonlySet<string>): boolean
/// ```
pub fn matches_agent_author(
    _login_1: Option<&str>,
    _authors_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesAgentAuthor")
}

/// ```typescript
/// renderAgentSection(findings: readonly Finding[], attribution?: AgentAttribution): string[]
/// ```
pub fn render_agent_section(
    _findings_1: &[crate::types::Finding],
    _attribution_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderAgentSection")
}
