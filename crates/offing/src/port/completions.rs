//! Scaffold for `src/completions.ts`.

const SOURCE: &str = "src/completions.ts";

/// ```typescript
/// commandSpecs(list: readonly CliCommand[]): CommandSpec[]
/// ```
pub fn command_specs(_list_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "commandSpecs")
}

/// ```typescript
/// callback_66_35(command)
/// ```
pub fn command_specs_callback_66_35(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_35")
}

/// ```typescript
/// callback_67_33(entry)
/// ```
pub fn command_specs_callback_67_33(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_33")
}

/// ```typescript
/// callback_72_42(entry)
/// ```
pub fn command_specs_callback_72_42(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_42")
}

/// ```typescript
/// withSubcommands(list: readonly CliCommand[]): CliCommand[]
/// ```
pub fn with_subcommands(
    _list_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "withSubcommands")
}

/// ```typescript
/// callback_83_32(command)
/// ```
pub fn with_subcommands_callback_83_32(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_32")
}

/// ```typescript
/// callback_86_26(name)
/// ```
pub fn with_subcommands_callback_86_26(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_26")
}

/// ```typescript
/// callback_86_52(command)
/// ```
pub fn with_subcommands_callback_86_26_callback_86_52(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_52")
}

/// ```typescript
/// callback_87_24(command)
/// ```
pub fn with_subcommands_callback_87_24(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_24")
}

/// ```typescript
/// subcommandWords(command: CliCommand, includeExtra: boolean): string
/// ```
pub fn subcommand_words(
    _command_1: &serde_json::Value,
    _include_extra_2: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "subcommandWords")
}

/// ```typescript
/// bash(): string
/// ```
pub fn bash() -> crate::StubResult<String> {
    crate::stub(SOURCE, "bash")
}

/// ```typescript
/// callback_99_30({ name, flags })
/// ```
pub fn bash_callback_99_30(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_30")
}

/// ```typescript
/// callback_101_10(command)
/// ```
pub fn bash_callback_101_10(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_10")
}

/// ```typescript
/// callback_110_45(c)
/// ```
pub fn bash_callback_110_45(_c_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_45")
}

/// ```typescript
/// zsh(): string
/// ```
pub fn zsh() -> crate::StubResult<String> {
    crate::stub(SOURCE, "zsh")
}

/// ```typescript
/// callback_133_65(command)
/// ```
pub fn zsh_callback_133_65(_command_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_65")
}

/// ```typescript
/// callback_134_33(command)
/// ```
pub fn zsh_callback_134_33(_command_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_33")
}

/// ```typescript
/// callback_136_7({ name, flags })
/// ```
pub fn zsh_callback_136_7(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_7")
}

/// ```typescript
/// callback_137_50(flag)
/// ```
pub fn zsh_callback_136_7_callback_137_50(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_50")
}

/// ```typescript
/// callback_141_10(command)
/// ```
pub fn zsh_callback_141_10(_command_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_10")
}

/// ```typescript
/// callback_147_28(c)
/// ```
pub fn zsh_callback_147_28(_c_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_28")
}

/// ```typescript
/// fish(): string
/// ```
pub fn fish() -> crate::StubResult<String> {
    crate::stub(SOURCE, "fish")
}

/// ```typescript
/// callback_172_21({ name })
/// ```
pub fn fish_callback_172_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_21")
}

/// ```typescript
/// callback_173_24(flag)
/// ```
pub fn fish_callback_173_24(_flag_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_24")
}

/// ```typescript
/// callback_175_7(command)
/// ```
pub fn fish_callback_175_7(_command_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_7")
}

/// ```typescript
/// callback_183_25({ name, flags })
/// ```
pub fn fish_callback_183_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_183_25")
}

/// ```typescript
/// callback_186_11(flag)
/// ```
pub fn fish_callback_183_25_callback_186_11(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_186_11")
}

/// ```typescript
/// callback_192_14(flag)
/// ```
pub fn fish_callback_183_25_callback_192_14(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_14")
}

/// ```typescript
/// renderCompletions(shell: CompletionShell): string
/// ```
pub fn render_completions(_shell_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCompletions")
}

/// ```typescript
/// isCompletionShell(value: string | undefined): value is CompletionShell
/// ```
pub fn is_completion_shell(_value_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCompletionShell")
}

/// ```typescript
/// renderExamples(): string
/// ```
pub fn render_examples() -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderExamples")
}

/// ```typescript
/// callback_209_45(c)
/// ```
pub fn render_examples_callback_209_45(
    _c_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_45")
}

/// ```typescript
/// translateComment(line: string): string
/// ```
pub fn translate_comment(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "translateComment")
}

/// ```typescript
/// callback_219_32(_, mark: string, comment: string)
/// ```
pub fn translate_comment_callback_219_32(
    _unnamed_1: &serde_json::Value,
    _mark_2: &str,
    _comment_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_32")
}

/// ```typescript
/// renderShortHelp(): string
/// ```
pub fn render_short_help() -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderShortHelp")
}

/// ```typescript
/// renderHelp(list: readonly CliCommand[] = commands): string
/// ```
pub fn render_help(_list_1: Option<&[serde_json::Value]>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderHelp")
}

/// ```typescript
/// callback_240_27(line, index)
/// ```
pub fn render_help_callback_240_27(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_240_27")
}

/// ```typescript
/// callback_245_15(left, right)
/// ```
pub fn render_help_callback_245_15(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_245_15")
}

/// ```typescript
/// callback_249_18(entry)
/// ```
pub fn render_help_callback_249_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_249_18")
}
