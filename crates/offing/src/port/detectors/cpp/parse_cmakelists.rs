//! Scaffold for `src/detectors/cpp/parse-cmakelists.ts`.

const SOURCE: &str = "src/detectors/cpp/parse-cmakelists.ts";

/// ```typescript
/// literal(token: Token | undefined): token is Token
/// ```
pub fn literal(_token_1: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// bracketComment(text: string, start: number): { equals: number; body: number } | undefined
/// ```
pub fn bracket_comment(
    _text_1: &str,
    _start_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "bracketComment")
}

/// ```typescript
/// new(private readonly text: string)
/// ```
pub fn command_scanner_new(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// scan(): Token[][] | undefined
/// ```
pub fn command_scanner_scan() -> crate::StubResult<Option<Vec<Vec<serde_json::Value>>>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// step(): boolean
/// ```
pub fn command_scanner_step() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "step")
}

/// ```typescript
/// emit(token: Token): void
/// ```
pub fn command_scanner_emit(_token_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "emit")
}

/// ```typescript
/// skipComment(): boolean
/// ```
pub fn command_scanner_skip_comment() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipComment")
}

/// ```typescript
/// open(): void
/// ```
pub fn command_scanner_open() -> crate::StubResult<()> {
    crate::stub(SOURCE, "open")
}

/// ```typescript
/// close(): boolean
/// ```
pub fn command_scanner_close() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "close")
}

/// ```typescript
/// readQuoted(): boolean
/// ```
pub fn command_scanner_read_quoted() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readQuoted")
}

/// ```typescript
/// readWord(): void
/// ```
pub fn command_scanner_read_word() -> crate::StubResult<()> {
    crate::stub(SOURCE, "readWord")
}

/// ```typescript
/// readCommands(contents: string): Token[][] | undefined
/// ```
pub fn read_commands(_contents_1: &str) -> crate::StubResult<Option<Vec<Vec<serde_json::Value>>>> {
    crate::stub(SOURCE, "readCommands")
}

/// ```typescript
/// callback_241_10(line)
/// ```
pub fn read_commands_callback_241_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_241_10")
}

/// ```typescript
/// cmakeMinimumRequired(args: readonly Token[]): CmakeMinimumVersionDeclaration | undefined
/// ```
pub fn cmake_minimum_required(
    _args_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "cmakeMinimumRequired")
}

/// ```typescript
/// callback_247_32(token)
/// ```
pub fn cmake_minimum_required_callback_247_32(
    _token_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_247_32")
}

/// ```typescript
/// languageStandard(args: readonly Token[]): CmakeLanguageStandardDeclaration | undefined
/// ```
pub fn language_standard(
    _args_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "languageStandard")
}

/// ```typescript
/// compilerCheck(args: readonly Token[]): CmakeCompilerCheckDeclaration | undefined
/// ```
pub fn compiler_check(
    _args_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "compilerCheck")
}

/// ```typescript
/// callback_264_26(token)
/// ```
pub fn compiler_check_callback_264_26(
    _token_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_264_26")
}

/// ```typescript
/// parseCmakeLists(contents: string): CmakeDeclaration[]
/// ```
pub fn parse_cmake_lists(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCmakeLists")
}
