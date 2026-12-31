//! Scaffold for `src/session-report/index.ts`.

const SOURCE: &str = "src/session-report/index.ts";

/// ```typescript
/// isSessionId(value: string): boolean
/// ```
pub fn is_session_id(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSessionId")
}

/// ```typescript
/// sessionReport(root: string, sessionId: string, options: StoreOptions = {}): Promise<SessionReport | undefined>
/// ```
pub fn session_report(
    _root_1: &str,
    _session_id_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "sessionReport")
}

/// ```typescript
/// callback_25_47(suggestion)
/// ```
pub fn session_report_callback_25_47(
    _suggestion_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_47")
}
