//! Scaffold for `src/github-action/agent-authors.ts`.

const SOURCE: &str = "src/github-action/agent-authors.ts";

/// ```typescript
/// trailerAgent(trailer: string): string | undefined
/// ```
pub fn trailer_agent(_trailer_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "trailerAgent")
}

/// ```typescript
/// agentAttribution(root: string, range: string, pullRequest: AgentPullRequest, authors: ReadonlySet<string>): AgentAttribution | undefined
/// ```
pub fn agent_attribution(
    _root_1: &str,
    _range_2: &str,
    _pull_request_3: &serde_json::Value,
    _authors_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "agentAttribution")
}

/// ```typescript
/// allowed(login: string | undefined): login is string
/// ```
pub fn agent_attribution_allowed(_login_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "allowed")
}

/// ```typescript
/// callback_37_46(login)
/// ```
pub fn agent_attribution_callback_37_46(
    _login_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_46")
}
