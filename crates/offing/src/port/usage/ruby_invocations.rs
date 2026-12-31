//! Scaffold for `src/usage/ruby-invocations.ts`.

const SOURCE: &str = "src/usage/ruby-invocations.ts";

/// ```typescript
/// rubyCloser(delimiter: string): string | undefined
/// ```
pub fn ruby_closer(_delimiter_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rubyCloser")
}

/// ```typescript
/// readQuotedRubyLiteral(line: string, start: number, quoted: string): RubyLiteral | undefined
/// ```
pub fn read_quoted_ruby_literal(
    _line_1: &str,
    _start_2: f64,
    _quoted_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readQuotedRubyLiteral")
}

/// ```typescript
/// scanRubyPercentBody(line: string, cursor: number, delimiter: string, closer: string, interpolating: boolean): RubyLiteral | undefined
/// ```
pub fn scan_ruby_percent_body(
    _line_1: &str,
    _cursor_2: f64,
    _delimiter_3: &str,
    _closer_4: &str,
    _interpolating_5: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scanRubyPercentBody")
}

/// ```typescript
/// readRubyLiteral(line: string, start: number): RubyLiteral | undefined
/// ```
pub fn read_ruby_literal(
    _line_1: &str,
    _start_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readRubyLiteral")
}

/// ```typescript
/// isRubyKind(value: string): value is RubyInvocation["kind"]
/// ```
pub fn is_ruby_kind(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRubyKind")
}

/// ```typescript
/// rubyArgumentStarts(line: string, cursor: number, next: string | undefined): boolean
/// ```
pub fn ruby_argument_starts(
    _line_1: &str,
    _cursor_2: f64,
    _next_3: Option<&str>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "rubyArgumentStarts")
}

/// ```typescript
/// rubyKeywordIsCall(line: string, masked: string, index: number, keywordLength: number): boolean
/// ```
pub fn ruby_keyword_is_call(
    _line_1: &str,
    _masked_2: &str,
    _index_3: f64,
    _keyword_length_4: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "rubyKeywordIsCall")
}

/// ```typescript
/// rubyKeywordIsMethodDefinition(masked: string, index: number): boolean
/// ```
pub fn ruby_keyword_is_method_definition(
    _masked_1: &str,
    _index_2: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "rubyKeywordIsMethodDefinition")
}

/// ```typescript
/// skipBlanks(line: string, from: number): number
/// ```
pub fn skip_blanks(_line_1: &str, _from_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "skipBlanks")
}

/// ```typescript
/// longLineSkip(line: string, lineNumber: number): RubyScanSkip
/// ```
pub fn long_line_skip(_line_1: &str, _line_number_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "longLineSkip")
}

/// ```typescript
/// rubyArgument(line: string, kind: RubyInvocation["kind"], from: number): RubyInvocation["argument"]
/// ```
pub fn ruby_argument(
    _line_1: &str,
    _kind_2: &serde_json::Value,
    _from_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rubyArgument")
}

/// ```typescript
/// scanRubyLine(line: string, masked: string, lineNumber: number, state: RubyScanState): void
/// ```
pub fn scan_ruby_line(
    _line_1: &str,
    _masked_2: &str,
    _line_number_3: f64,
    _state_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanRubyLine")
}

/// ```typescript
/// rubyInvocations(lines: readonly string[], maskedLines: readonly string[]): RubyInvocationScan
/// ```
pub fn ruby_invocations(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rubyInvocations")
}
