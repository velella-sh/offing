//! Scaffold for `src/detectors/android/parse-build-gradle.ts`.

const SOURCE: &str = "src/detectors/android/parse-build-gradle.ts";

/// ```typescript
/// androidBlocks(masked: string): Array<[number, number]>
/// ```
pub fn android_blocks(_masked_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "androidBlocks")
}

/// ```typescript
/// isSpace(code: number): boolean
/// ```
pub fn is_space(_code_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSpace")
}

/// ```typescript
/// atComment(source: string, offset: number): boolean
/// ```
pub fn at_comment(_source_1: &str, _offset_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "atComment")
}

/// ```typescript
/// skipSpaces(source: string, from: number): number
/// ```
pub fn skip_spaces(_source_1: &str, _from_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "skipSpaces")
}

/// ```typescript
/// literalStart(source: string, offset: number): { index: number; inParens: boolean }
/// ```
pub fn literal_start(_source_1: &str, _offset_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "literalStart")
}

/// ```typescript
/// readQuoted(source: string, start: number): { value: string; end: number } | undefined
/// ```
pub fn read_quoted(_source_1: &str, _start_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readQuoted")
}

/// ```typescript
/// hasValidTrail(source: string, end: number, inParens: boolean): boolean
/// ```
pub fn has_valid_trail(
    _source_1: &str,
    _end_2: f64,
    _in_parens_3: bool,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasValidTrail")
}

/// ```typescript
/// readBareNumber(source: string, start: number, inParens: boolean): string | undefined
/// ```
pub fn read_bare_number(
    _source_1: &str,
    _start_2: f64,
    _in_parens_3: bool,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readBareNumber")
}

/// ```typescript
/// isQuote(code: number): boolean
/// ```
pub fn is_quote(_code_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isQuote")
}

/// ```typescript
/// isTerminator(code: number): boolean
/// ```
pub fn is_terminator(_code_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTerminator")
}

/// ```typescript
/// readBuildToolsLiteral(source: string, index: number, inParens: boolean): string | undefined
/// ```
pub fn read_build_tools_literal(
    _source_1: &str,
    _index_2: f64,
    _in_parens_3: bool,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readBuildToolsLiteral")
}

/// ```typescript
/// readSdkNumberLiteral(source: string, index: number, inParens: boolean): string | undefined
/// ```
pub fn read_sdk_number_literal(
    _source_1: &str,
    _index_2: f64,
    _in_parens_3: bool,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readSdkNumberLiteral")
}

/// ```typescript
/// readLiteral(source: string, offset: number, kind: AndroidSdkKind): string | undefined
/// ```
pub fn read_literal(
    _source_1: &str,
    _offset_2: f64,
    _kind_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readLiteral")
}

/// ```typescript
/// parseAndroidBuildGradle(contents: string): AndroidSdkDeclaration[]
/// ```
pub fn parse_android_build_gradle(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseAndroidBuildGradle")
}

/// ```typescript
/// add(declaration: AndroidSdkDeclaration)
/// ```
pub fn parse_android_build_gradle_add(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// callback_221_21(left, right)
/// ```
pub fn parse_android_build_gradle_callback_221_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_21")
}
