//! Scaffold for `src/usage/masking.ts`.

const SOURCE: &str = "src/usage/masking.ts";

/// ```typescript
/// rubyPercentOpen(line: string, index: number): RubyPercentState | undefined
/// ```
pub fn ruby_percent_open(
    _line_1: &str,
    _index_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rubyPercentOpen")
}

/// ```typescript
/// rubyPercentClose(line: string, from: number, state: RubyPercentState): number | undefined
/// ```
pub fn ruby_percent_close(
    _line_1: &str,
    _from_2: f64,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "rubyPercentClose")
}

/// ```typescript
/// rubyRegexMayStart(line: string, index: number): boolean
/// ```
pub fn ruby_regex_may_start(_line_1: &str, _index_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "rubyRegexMayStart")
}

/// ```typescript
/// rubyRegexEnd(line: string, start: number): number | undefined
/// ```
pub fn ruby_regex_end(_line_1: &str, _start_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "rubyRegexEnd")
}

/// ```typescript
/// csharpVerbatimEnd(line: string, from: number): number | undefined
/// ```
pub fn csharp_verbatim_end(_line_1: &str, _from_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "csharpVerbatimEnd")
}

/// ```typescript
/// characterAt(cursor: MaskCursor): string
/// ```
pub fn character_at(_cursor_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "characterAt")
}

/// ```typescript
/// nextAt(cursor: MaskCursor): string | undefined
/// ```
pub fn next_at(_cursor_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "nextAt")
}

/// ```typescript
/// blankRange(cursor: MaskCursor, from: number, to: number): void
/// ```
pub fn blank_range(
    _cursor_1: &serde_json::Value,
    _from_2: f64,
    _to_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "blankRange")
}

/// ```typescript
/// blankRest(cursor: MaskCursor): void
/// ```
pub fn blank_rest(_cursor_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "blankRest")
}

/// ```typescript
/// maskedText(cursor: MaskCursor): string
/// ```
pub fn masked_text(_cursor_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "maskedText")
}

/// ```typescript
/// heredocTerminator(match: RegExpExecArray | null): string | undefined
/// ```
pub fn heredoc_terminator(
    _ts_match_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "heredocTerminator")
}

/// ```typescript
/// maskBlockComment(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_block_comment(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskBlockComment")
}

/// ```typescript
/// closeBlockComment(cursor: MaskCursor, language: SourceLanguage, state: MaskState): void
/// ```
pub fn close_block_comment(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "closeBlockComment")
}

/// ```typescript
/// maskOpenQuote(cursor: MaskCursor): MaskOutcome | undefined
/// ```
pub fn mask_open_quote(
    _cursor_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskOpenQuote")
}

/// ```typescript
/// maskSwiftMultiline(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_swift_multiline(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskSwiftMultiline")
}

/// ```typescript
/// maskRubyCharacter(cursor: MaskCursor, language: SourceLanguage): MaskOutcome | undefined
/// ```
pub fn mask_ruby_character(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskRubyCharacter")
}

/// ```typescript
/// maskRubyRegexp(cursor: MaskCursor, language: SourceLanguage): MaskOutcome | undefined
/// ```
pub fn mask_ruby_regexp(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskRubyRegexp")
}

/// ```typescript
/// maskRubyPercent(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_ruby_percent(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskRubyPercent")
}

/// ```typescript
/// maskPhpHeredoc(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_php_heredoc(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskPhpHeredoc")
}

/// ```typescript
/// maskRubyHeredoc(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_ruby_heredoc(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskRubyHeredoc")
}

/// ```typescript
/// maskCsharpVerbatim(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_csharp_verbatim(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskCsharpVerbatim")
}

/// ```typescript
/// maskQuoteOpen(cursor: MaskCursor, language: SourceLanguage): MaskOutcome | undefined
/// ```
pub fn mask_quote_open(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskQuoteOpen")
}

/// ```typescript
/// maskBlockCommentOpen(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome | undefined
/// ```
pub fn mask_block_comment_open(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskBlockCommentOpen")
}

/// ```typescript
/// isLineCommentStart(cursor: MaskCursor, language: SourceLanguage): boolean
/// ```
pub fn is_line_comment_start(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLineCommentStart")
}

/// ```typescript
/// maskLineComment(cursor: MaskCursor, language: SourceLanguage): MaskOutcome | undefined
/// ```
pub fn mask_line_comment(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskLineComment")
}

/// ```typescript
/// scanMaskedLine(cursor: MaskCursor, language: SourceLanguage, state: MaskState): MaskOutcome
/// ```
pub fn scan_masked_line(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanMaskedLine")
}

/// ```typescript
/// maskRubyWholeLine(line: string, state: MaskState): string | undefined
/// ```
pub fn mask_ruby_whole_line(
    _line_1: &str,
    _state_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "maskRubyWholeLine")
}

/// ```typescript
/// maskPhpWholeLine(line: string, state: MaskState): string | undefined
/// ```
pub fn mask_php_whole_line(
    _line_1: &str,
    _state_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "maskPhpWholeLine")
}

/// ```typescript
/// maskWholeLine(line: string, language: SourceLanguage, state: MaskState): string | undefined
/// ```
pub fn mask_whole_line(
    _line_1: &str,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "maskWholeLine")
}

/// ```typescript
/// openMaskCursor(line: string, language: SourceLanguage, state: MaskState): MaskCursor | undefined
/// ```
pub fn open_mask_cursor(
    _line_1: &str,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "openMaskCursor")
}

/// ```typescript
/// resumeCarriedLiteral(cursor: MaskCursor, language: SourceLanguage, state: MaskState): string | undefined
/// ```
pub fn resume_carried_literal(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resumeCarriedLiteral")
}

/// ```typescript
/// commitCarriedQuote(cursor: MaskCursor, language: SourceLanguage, state: MaskState): void
/// ```
pub fn commit_carried_quote(
    _cursor_1: &serde_json::Value,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "commitCarriedQuote")
}

/// ```typescript
/// maskCodeLine(line: string, language: SourceLanguage, state: MaskState): string
/// ```
pub fn mask_code_line(
    _line_1: &str,
    _language_2: &crate::types::SourceLanguage,
    _state_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "maskCodeLine")
}
