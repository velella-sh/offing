//! Scaffold for `src/errors.ts`.

const SOURCE: &str = "src/errors.ts";

/// ```typescript
/// renderActionable(message: ActionableMessage): { message: string; appendix: string }
/// ```
pub fn render_actionable(
    _message_1: &crate::types::ActionableMessage,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renderActionable")
}

/// ```typescript
/// unsupportedNodeVersion(version = process.versions.node): ActionableMessage | undefined
/// ```
pub fn unsupported_node_version(
    _version_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::ActionableMessage>> {
    crate::stub(SOURCE, "unsupportedNodeVersion")
}

/// ```typescript
/// unreadablePath(path: string, problem: "missing" | "not-directory" | "unreadable"): ActionableMessage
/// ```
pub fn unreadable_path(
    _path_1: &str,
    _problem_2: &str,
) -> crate::StubResult<crate::types::ActionableMessage> {
    crate::stub(SOURCE, "unreadablePath")
}

/// ```typescript
/// invalidConfig(detail: string): ActionableMessage
/// ```
pub fn invalid_config(_detail_1: &str) -> crate::StubResult<crate::types::ActionableMessage> {
    crate::stub(SOURCE, "invalidConfig")
}

/// ```typescript
/// isOfflineDataUpdateFailure(detail: string): boolean
/// ```
pub fn is_offline_data_update_failure(_detail_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isOfflineDataUpdateFailure")
}

/// ```typescript
/// offlineDataUpdate(detail: string): ActionableMessage
/// ```
pub fn offline_data_update(_detail_1: &str) -> crate::StubResult<crate::types::ActionableMessage> {
    crate::stub(SOURCE, "offlineDataUpdate")
}

/// ```typescript
/// unexpectedFailure(error: unknown, debug: boolean): { message: string; appendix: string }
/// ```
pub fn unexpected_failure(
    _error_1: &serde_json::Value,
    _debug_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unexpectedFailure")
}
