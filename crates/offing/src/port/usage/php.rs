//! Scaffold for `src/usage/php.ts`.

const SOURCE: &str = "src/usage/php.ts";

/// ```typescript
/// readPhpLiteral(line: string, start: number): PhpLiteral | undefined
/// ```
pub fn read_php_literal(
    _line_1: &str,
    _start_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPhpLiteral")
}

/// ```typescript
/// phpNormalizeName(value: string): string
/// ```
pub fn php_normalize_name(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "phpNormalizeName")
}

/// ```typescript
/// phpLastSegment(name: string): string
/// ```
pub fn php_last_segment(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "phpLastSegment")
}

/// ```typescript
/// readPhpName(line: string, cursor: number): { raw: string; column: number; end: number } | undefined
/// ```
pub fn read_php_name(
    _line_1: &str,
    _cursor_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPhpName")
}

/// ```typescript
/// phpWordAt(line: string, cursor: number, word: string): boolean
/// ```
pub fn php_word_at(_line_1: &str, _cursor_2: f64, _word_3: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "phpWordAt")
}

/// ```typescript
/// readPhpGroup(line: string, prefix: string, brace: number): | { imports: Array<{ module: string; column: number }>; aliases: Array<{ local: string; target: string }> }
///   | undefined
/// ```
pub fn read_php_group(
    _line_1: &str,
    _prefix_2: &str,
    _brace_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPhpGroup")
}

/// ```typescript
/// readPhpUse(line: string, start: number): | { imports: Array<{ module: string; column: number }>; aliases: Array<{ local: string; target: string }> }
///   | undefined
/// ```
pub fn read_php_use(_line_1: &str, _start_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPhpUse")
}

/// ```typescript
/// skipSpace(): void
/// ```
pub fn read_php_use_skip_space() -> crate::StubResult<()> {
    crate::stub(SOURCE, "skipSpace")
}

/// ```typescript
/// resolvePhpAlias(name: string, assigned: ReadonlyMap<string, string>, memo: Map<string, string | undefined>): string | undefined
/// ```
pub fn resolve_php_alias(
    _name_1: &str,
    _assigned_2: &serde_json::Value,
    _memo_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resolvePhpAlias")
}

/// ```typescript
/// phpUses(lines: readonly string[], maskedLines: readonly string[]): PhpUseScan
/// ```
pub fn php_uses(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "phpUses")
}

/// ```typescript
/// phpCallForms(target: string, aliases: readonly PhpAlias[]): PhpCallForm[]
/// ```
pub fn php_call_forms(
    _target_1: &str,
    _aliases_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "phpCallForms")
}

/// ```typescript
/// formFor(receiver: string): PhpCallForm
/// ```
pub fn php_call_forms_form_for(_receiver_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "formFor")
}

/// ```typescript
/// phpCallPattern(forms: readonly PhpCallForm[]): RegExp
/// ```
pub fn php_call_pattern(_forms_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "phpCallPattern")
}

/// ```typescript
/// callback_295_35(left, right)
/// ```
pub fn php_call_pattern_callback_295_35(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_295_35")
}

/// ```typescript
/// callback_296_29(form)
/// ```
pub fn php_call_pattern_callback_296_29(
    _form_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_296_29")
}

/// ```typescript
/// callback_299_12(segment)
/// ```
pub fn php_call_pattern_callback_296_29_callback_299_12(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_299_12")
}

/// ```typescript
/// phpVariableCalls(lines: readonly string[], maskedLines: readonly string[]): PhpDynamicHit[]
/// ```
pub fn php_variable_calls(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "phpVariableCalls")
}

/// ```typescript
/// phpRequireAt(line: string, matchIndex: number, keywordLength: number): Omit<PhpRequire, "line">
/// ```
pub fn php_require_at(
    _line_1: &str,
    _match_index_2: f64,
    _keyword_length_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "phpRequireAt")
}

/// ```typescript
/// phpRequires(lines: readonly string[], maskedLines: readonly string[]): { requires: PhpRequire[]; skips: PhpScanSkip[] }
/// ```
pub fn php_requires(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "phpRequires")
}

/// ```typescript
/// phpImportsFromRequires(lines: readonly string[], maskedLines: readonly string[]): ImportReference[]
/// ```
pub fn php_imports_from_requires(
    _lines_1: &[String],
    _masked_lines_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "phpImportsFromRequires")
}
