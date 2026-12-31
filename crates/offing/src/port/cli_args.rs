//! Scaffold for `src/cli-args.ts`.

const SOURCE: &str = "src/cli-args.ts";

/// ```typescript
/// guardOptionCount(args: readonly string[]): number
/// ```
pub fn guard_option_count(_args_1: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "guardOptionCount")
}

/// ```typescript
/// cliOptionArgs(args: readonly string[]): readonly string[]
/// ```
pub fn cli_option_args(_args_1: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "cliOptionArgs")
}

/// ```typescript
/// callback_14_39(argument)
/// ```
pub fn cli_option_args_callback_14_39(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_39")
}
