//! Scaffold for `src/detectors/swift/parse-package-swift.ts`.

const SOURCE: &str = "src/detectors/swift/parse-package-swift.ts";

/// ```typescript
/// blankPreservingNewlines(contents: string, from: number, to: number): string
/// ```
pub fn blank_preserving_newlines(
    _contents_1: &str,
    _from_2: f64,
    _to_3: f64,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blankPreservingNewlines")
}

/// ```typescript
/// stripBlockComments(contents: string): string
/// ```
pub fn strip_block_comments(_contents_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stripBlockComments")
}

/// ```typescript
/// flushKeep(state: StripState, until: number): void
/// ```
pub fn flush_keep(_state_1: &serde_json::Value, _until_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "flushKeep")
}

/// ```typescript
/// stripCode(state: StripState): void
/// ```
pub fn strip_code(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stripCode")
}

/// ```typescript
/// stripLineComment(state: StripState): void
/// ```
pub fn strip_line_comment(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stripLineComment")
}

/// ```typescript
/// stripBlock(state: StripState): void
/// ```
pub fn strip_block(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stripBlock")
}

/// ```typescript
/// stripLineString(state: StripState): void
/// ```
pub fn strip_line_string(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stripLineString")
}

/// ```typescript
/// stripMultiString(state: StripState): void
/// ```
pub fn strip_multi_string(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stripMultiString")
}

/// ```typescript
/// blankStringsAndLineComments(contents: string): string
/// ```
pub fn blank_strings_and_line_comments(_contents_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blankStringsAndLineComments")
}

/// ```typescript
/// flushMaskKeep(state: MaskState, until: number): void
/// ```
pub fn flush_mask_keep(_state_1: &serde_json::Value, _until_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "flushMaskKeep")
}

/// ```typescript
/// blankPending(state: MaskState, until: number): void
/// ```
pub fn blank_pending(_state_1: &serde_json::Value, _until_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "blankPending")
}

/// ```typescript
/// maskCode(state: MaskState): void
/// ```
pub fn mask_code(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "maskCode")
}

/// ```typescript
/// maskLineComment(state: MaskState): void
/// ```
pub fn mask_line_comment(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "maskLineComment")
}

/// ```typescript
/// maskLineString(state: MaskState): void
/// ```
pub fn mask_line_string(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "maskLineString")
}

/// ```typescript
/// maskMultiString(state: MaskState): void
/// ```
pub fn mask_multi_string(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "maskMultiString")
}

/// ```typescript
/// stringLiteral(raw: string | undefined): string | undefined
/// ```
pub fn string_literal(_raw_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stringLiteral")
}

/// ```typescript
/// closingQuote(code: string, open: number): number
/// ```
pub fn closing_quote(_code_1: &str, _open_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "closingQuote")
}

/// ```typescript
/// closingParenthesis(code: string, open: number): number
/// ```
pub fn closing_parenthesis(_code_1: &str, _open_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "closingParenthesis")
}

/// ```typescript
/// packageFromCall(code: string, open: number, line: number): { declaration?: SwiftPackageDependencyDeclaration; end: number } | undefined
/// ```
pub fn package_from_call(
    _code_1: &str,
    _open_2: f64,
    _line_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageFromCall")
}

/// ```typescript
/// packageDeclaration(body: string, line: number): SwiftPackageDependencyDeclaration | undefined
/// ```
pub fn package_declaration(
    _body_1: &str,
    _line_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageDeclaration")
}

/// ```typescript
/// packagesOnLine(code: string, masked: string, line: number): SwiftPackageDependencyDeclaration[]
/// ```
pub fn packages_on_line(
    _code_1: &str,
    _masked_2: &str,
    _line_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packagesOnLine")
}

/// ```typescript
/// parsePackageSwift(contents: string): PackageSwiftDeclaration[]
/// ```
pub fn parse_package_swift(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePackageSwift")
}
