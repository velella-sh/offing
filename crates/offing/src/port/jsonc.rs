//! Scaffold for `src/jsonc.ts`.

const SOURCE: &str = "src/jsonc.ts";

/// ```typescript
/// isLineBreak(char: string | undefined): boolean
/// ```
pub fn is_line_break(_char_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLineBreak")
}

/// ```typescript
/// endOfLineComment(contents: string, start: number): number
/// ```
pub fn end_of_line_comment(_contents_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "endOfLineComment")
}

/// ```typescript
/// endOfBlockComment(contents: string, start: number): number
/// ```
pub fn end_of_block_comment(_contents_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "endOfBlockComment")
}

/// ```typescript
/// endOfString(contents: string, start: number): number
/// ```
pub fn end_of_string(_contents_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "endOfString")
}

/// ```typescript
/// isTrailingComma(contents: string, index: number): boolean
/// ```
pub fn is_trailing_comma(_contents_1: &str, _index_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTrailingComma")
}

/// ```typescript
/// stripJsonc(contents: string): string
/// ```
pub fn strip_jsonc(_contents_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stripJsonc")
}
