//! Scaffold for `src/dependency-bot-companion/adapter.ts`.

const SOURCE: &str = "src/dependency-bot-companion/adapter.ts";

/// ```typescript
/// originalBase(root: string, base: string, head: string): string
/// ```
pub fn original_base(_root_1: &str, _base_2: &str, _head_3: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "originalBase")
}

/// ```typescript
/// companionActionSummary(root: string, env: NodeJS.ProcessEnv, payload: unknown): Promise<string>
/// ```
pub fn companion_action_summary(
    _root_1: &str,
    _env_2: &serde_json::Value,
    _payload_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "companionActionSummary")
}

/// ```typescript
/// onExceptions(entries)
/// ```
pub fn companion_action_summary_on_exceptions(
    _entries_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onExceptions")
}
