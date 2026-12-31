//! Scaffold for `src/cli.ts`.

const SOURCE: &str = "src/cli.ts";

/// ```typescript
/// callback_14_29(argument)
/// ```
pub fn callback_14_29(_argument_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_29")
}

/// ```typescript
/// isVersionRequest(args: readonly string[]): boolean
/// ```
pub fn is_version_request(_args_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isVersionRequest")
}

/// ```typescript
/// isHookRequest(args: readonly string[]): boolean
/// ```
pub fn is_hook_request(_args_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isHookRequest")
}

/// ```typescript
/// runPromptFastPath(args: readonly string[]): Promise<boolean>
/// ```
pub fn run_prompt_fast_path(_args_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "runPromptFastPath")
}
