//! Scaffold for `src/commands/internal/failure.ts`.

const SOURCE: &str = "src/commands/internal/failure.ts";

/// ```typescript
/// bindContext(ctx: CommandContext): void
/// ```
pub fn bind_context(_ctx_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "bindContext")
}

/// ```typescript
/// fail(kind: FailureClass, message: string, appendix = "", reason?: ErrorCode): number
/// ```
pub fn fail(
    _kind_1: &serde_json::Value,
    _message_2: &str,
    _appendix_3: Option<&serde_json::Value>,
    _reason_4: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fail")
}

/// ```typescript
/// createCommandContext(rawArgs: readonly string[], help: string, completionScript: CommandContext["completionScript"] = () => undefined): CommandContext
/// ```
pub fn create_command_context(
    _raw_args_1: &[String],
    _help_2: &str,
    _completion_script_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createCommandContext")
}

/// ```typescript
/// callback_25_58()
/// ```
pub fn create_command_context_callback_25_58() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_58")
}

/// ```typescript
/// callback_27_31(argument)
/// ```
pub fn create_command_context_callback_27_31(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_31")
}

/// ```typescript
/// fail(kind, message, appendix = "", reason = DEFAULT_REASONS[kind])
/// ```
pub fn create_command_context_fail(
    _kind_1: &serde_json::Value,
    _message_2: &serde_json::Value,
    _appendix_3: Option<&serde_json::Value>,
    _reason_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fail")
}

/// ```typescript
/// failActionable(kind, actionable)
/// ```
pub fn create_command_context_fail_actionable(
    _kind_1: &serde_json::Value,
    _actionable_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "failActionable")
}

/// ```typescript
/// failError(error, appendix = "")
/// ```
pub fn create_command_context_fail_error(
    _error_1: &serde_json::Value,
    _appendix_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "failError")
}
