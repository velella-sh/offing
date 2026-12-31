//! Scaffold for `src/detectors/android/gradle-scan.ts`.

const SOURCE: &str = "src/detectors/android/gradle-scan.ts";

/// ```typescript
/// isLiteralVersion(value: string): boolean
/// ```
pub fn is_literal_version(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLiteralVersion")
}

/// ```typescript
/// blankNonNewlines(text: string): string
/// ```
pub fn blank_non_newlines(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blankNonNewlines")
}

/// ```typescript
/// startsMaskedSpan(source: string, index: number): boolean
/// ```
pub fn starts_masked_span(_source_1: &str, _index_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "startsMaskedSpan")
}

/// ```typescript
/// maskDelimited(source: string, index: number, close: string, openLength: number): MaskedSpan | undefined
/// ```
pub fn mask_delimited(
    _source_1: &str,
    _index_2: f64,
    _close_3: &str,
    _open_length_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskDelimited")
}

/// ```typescript
/// maskQuoted(source: string, index: number): MaskedSpan | undefined
/// ```
pub fn mask_quoted(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskQuoted")
}

/// ```typescript
/// maskSpan(source: string, index: number): MaskedSpan | undefined
/// ```
pub fn mask_span(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskSpan")
}

/// ```typescript
/// plainEnd(source: string, from: number): number
/// ```
pub fn plain_end(_source_1: &str, _from_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "plainEnd")
}

/// ```typescript
/// maskGradleSource(source: string): string | undefined
/// ```
pub fn mask_gradle_source(_source_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "maskGradleSource")
}

/// ```typescript
/// blankOverlongLines(text: string): string
/// ```
pub fn blank_overlong_lines(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blankOverlongLines")
}

/// ```typescript
/// callback_116_10(line)
/// ```
pub fn blank_overlong_lines_callback_116_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_10")
}

/// ```typescript
/// lineIndex(text: string): LineIndex
/// ```
pub fn line_index(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineIndex")
}

/// ```typescript
/// lineAt(offset: number): number
/// ```
pub fn line_index_line_at(_offset_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// lineLengthAt(offset: number): number
/// ```
pub fn line_index_line_length_at(_offset_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineLengthAt")
}
