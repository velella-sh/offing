//! Scaffold for `src/agent-hooks/hosts/cursor.ts`.

const SOURCE: &str = "src/agent-hooks/hosts/cursor.ts";

/// ```typescript
/// ruleReport(result: InitCursorHooksResult["rule"], dryRun: boolean): string
/// ```
pub fn rule_report(_result_1: &serde_json::Value, _dry_run_2: bool) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ruleReport")
}

/// ```typescript
/// setup(options)
/// ```
pub fn setup(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setup")
}
