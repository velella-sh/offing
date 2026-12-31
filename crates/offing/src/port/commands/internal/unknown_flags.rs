//! Scaffold for `src/commands/internal/unknown-flags.ts`.

const SOURCE: &str = "src/commands/internal/unknown-flags.ts";

/// ```typescript
/// documentedFlags(command: CliCommand): string[]
/// ```
pub fn documented_flags(_command_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "documentedFlags")
}

/// ```typescript
/// unknownFlag(name: string, args: readonly string[], commands: readonly CliCommand[]): string | undefined
/// ```
pub fn unknown_flag(
    _name_1: &str,
    _args_2: &[String],
    _commands_3: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "unknownFlag")
}

/// ```typescript
/// callback_46_24(command)
/// ```
pub fn unknown_flag_callback_46_24(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_24")
}

/// ```typescript
/// callback_48_20(argument, index)
/// ```
pub fn unknown_flag_callback_48_20(
    _argument_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_20")
}
