//! Scaffold for `src/detectors/shell/parse-powershell.ts`.

const SOURCE: &str = "src/detectors/shell/parse-powershell.ts";

/// ```typescript
/// parsePowerShell(contents: string): PowerShellVersionDeclaration[]
/// ```
pub fn parse_power_shell(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePowerShell")
}

/// ```typescript
/// callback_63_50(a, b)
/// ```
pub fn parse_power_shell_callback_63_50(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_50")
}

/// ```typescript
/// scanToken(state: LexState): boolean
/// ```
pub fn scan_token(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "scanToken")
}

/// ```typescript
/// skipBlockComment(state: LexState): boolean
/// ```
pub fn skip_block_comment(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipBlockComment")
}

/// ```typescript
/// readComment(state: LexState): void
/// ```
pub fn read_comment(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readComment")
}

/// ```typescript
/// readHereString(state: LexState): boolean
/// ```
pub fn read_here_string(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readHereString")
}

/// ```typescript
/// readQuoted(state: LexState): boolean
/// ```
pub fn read_quoted(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readQuoted")
}

/// ```typescript
/// readBacktick(state: LexState): void
/// ```
pub fn read_backtick(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readBacktick")
}

/// ```typescript
/// readPunctuationOrWord(state: LexState): boolean
/// ```
pub fn read_punctuation_or_word(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readPunctuationOrWord")
}

/// ```typescript
/// manifestVersions(tokens: Token[], lines: string[]): PowerShellVersionDeclaration[] | undefined
/// ```
pub fn manifest_versions(
    _tokens_1: &[serde_json::Value],
    _lines_2: &[String],
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "manifestVersions")
}

/// ```typescript
/// manifestVersionAt(tokens: Token[], lines: string[], n: number): PowerShellVersionDeclaration | undefined
/// ```
pub fn manifest_version_at(
    _tokens_1: &[serde_json::Value],
    _lines_2: &[String],
    _n_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "manifestVersionAt")
}
