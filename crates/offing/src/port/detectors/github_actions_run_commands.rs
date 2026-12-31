//! Scaffold for `src/detectors/github-actions-run-commands.ts`.

const SOURCE: &str = "src/detectors/github-actions-run-commands.ts";

/// ```typescript
/// withoutHeredocs(script: string): string
/// ```
pub fn without_heredocs(_script_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withoutHeredocs")
}

/// ```typescript
/// callback_20_10(line)
/// ```
pub fn without_heredocs_callback_20_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_10")
}

/// ```typescript
/// withoutPrefix(words: string[]): string[]
/// ```
pub fn without_prefix(_words_1: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "withoutPrefix")
}

/// ```typescript
/// callback_34_5(word, index)
/// ```
pub fn without_prefix_callback_34_5(
    _word_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_5")
}

/// ```typescript
/// shellCommands(script: string): ShellCommand[]
/// ```
pub fn shell_commands(_script_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "shellCommands")
}

/// ```typescript
/// endWord()
/// ```
pub fn shell_commands_end_word() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "endWord")
}

/// ```typescript
/// endCommand()
/// ```
pub fn shell_commands_end_command() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "endCommand")
}
