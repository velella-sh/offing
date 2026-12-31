//! Scaffold for `src/session-report/redact.ts`.

const SOURCE: &str = "src/session-report/redact.ts";

/// ```typescript
/// sessionLabel(sessionId: string): string
/// ```
pub fn session_label(_session_id_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "sessionLabel")
}

/// ```typescript
/// publicToken(value: string): string
/// ```
pub fn public_token(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "publicToken")
}
