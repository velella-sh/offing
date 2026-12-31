//! Scaffold for `src/cli-main.ts`.

const SOURCE: &str = "src/cli-main.ts";

/// ```typescript
/// selectLanguage(args: readonly string[], flag: string | undefined): void
/// ```
pub fn select_language(_args_1: &[String], _flag_2: Option<&str>) -> crate::StubResult<()> {
    crate::stub(SOURCE, "selectLanguage")
}

/// ```typescript
/// callback_15_26(argument)
/// ```
pub fn select_language_callback_15_26(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_26")
}

/// ```typescript
/// callback_16_31(command)
/// ```
pub fn select_language_callback_16_31(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_16_31")
}

/// ```typescript
/// main(input: readonly string[]): Promise<number>
/// ```
pub fn main(_input_1: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "main")
}

/// ```typescript
/// callback_26_54(shell)
/// ```
pub fn main_callback_26_54(_shell_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_54")
}

/// ```typescript
/// callback_30_34(argument)
/// ```
pub fn main_callback_30_34(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_34")
}

/// ```typescript
/// callback_32_58(command)
/// ```
pub fn main_callback_32_58(_command_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_58")
}

/// ```typescript
/// callback_49_33(candidate)
/// ```
pub fn main_callback_49_33(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_33")
}

/// ```typescript
/// run(rawArgs: readonly string[] = process.argv.slice(2)): Promise<number>
/// ```
pub fn run(_raw_args_1: Option<&[String]>) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// reportCliFailure(error: unknown, rawArgs: readonly string[]): number
/// ```
pub fn report_cli_failure(
    _error_1: &serde_json::Value,
    _raw_args_2: &[String],
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "reportCliFailure")
}
