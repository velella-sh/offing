//! Scaffold for `src/commands/rollback-readiness.ts`.

const SOURCE: &str = "src/commands/rollback-readiness.ts";

/// ```typescript
/// candidateError(candidates: readonly string[]): string | undefined
/// ```
pub fn candidate_error(_candidates_1: &[String]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "candidateError")
}

/// ```typescript
/// callback_22_23(tag)
/// ```
pub fn candidate_error_callback_22_23(
    _tag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_23")
}

/// ```typescript
/// parseWindow(windows: readonly string[], supportUntil: string | undefined): number | string
/// ```
pub fn parse_window(
    _windows_1: &[String],
    _support_until_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseWindow")
}

/// ```typescript
/// readRollbackArgs(args: readonly string[])
/// ```
pub fn read_rollback_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRollbackArgs")
}

/// ```typescript
/// rollbackOptions(values: ReturnType<typeof readRollbackArgs>["values"]): Omit<RollbackReadinessArgs, "releaseRef" | "candidates"> | string
/// ```
pub fn rollback_options(_values_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rollbackOptions")
}

/// ```typescript
/// parseRollbackReadinessArgs(args: readonly string[]): RollbackReadinessArgs | string
/// ```
pub fn parse_rollback_readiness_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseRollbackReadinessArgs")
}

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_117_27({ verdict })
/// ```
pub fn run_callback_117_27(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_117_27")
}
