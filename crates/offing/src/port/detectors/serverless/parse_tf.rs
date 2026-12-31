//! Scaffold for `src/detectors/serverless/parse-tf.ts`.

const SOURCE: &str = "src/detectors/serverless/parse-tf.ts";

/// ```typescript
/// blankNonNewlines(text: string): string
/// ```
pub fn blank_non_newlines(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blankNonNewlines")
}

/// ```typescript
/// maskBlockComment(state: MaskState): boolean | undefined
/// ```
pub fn mask_block_comment(_state_1: &serde_json::Value) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "maskBlockComment")
}

/// ```typescript
/// maskLineComment(state: MaskState): boolean | undefined
/// ```
pub fn mask_line_comment(_state_1: &serde_json::Value) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "maskLineComment")
}

/// ```typescript
/// maskHeredoc(state: MaskState): boolean | undefined
/// ```
pub fn mask_heredoc(_state_1: &serde_json::Value) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "maskHeredoc")
}

/// ```typescript
/// maskString(state: MaskState): boolean | undefined
/// ```
pub fn mask_string(_state_1: &serde_json::Value) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "maskString")
}

/// ```typescript
/// maskPlain(state: MaskState): boolean
/// ```
pub fn mask_plain(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "maskPlain")
}

/// ```typescript
/// maskHcl(source: string): string | undefined
/// ```
pub fn mask_hcl(_source_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "maskHcl")
}

/// ```typescript
/// maskToken(state: MaskState): boolean
/// ```
pub fn mask_token(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "maskToken")
}

/// ```typescript
/// blankOverlongLines(text: string): string
/// ```
pub fn blank_overlong_lines(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blankOverlongLines")
}

/// ```typescript
/// callback_175_10(line)
/// ```
pub fn blank_overlong_lines_callback_175_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_10")
}

/// ```typescript
/// lineAt(text: string, offset: number): number
/// ```
pub fn line_at(_text_1: &str, _offset_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// isWordChar(character: string | undefined): boolean
/// ```
pub fn is_word_char(_character_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWordChar")
}

/// ```typescript
/// blockBody(masked: string, openBrace: number): [number, number] | undefined
/// ```
pub fn block_body(
    _masked_1: &str,
    _open_brace_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "blockBody")
}

/// ```typescript
/// directBlocks(masked: string, start: number, end: number, name: string): Array<[number, number]>
/// ```
pub fn direct_blocks(
    _masked_1: &str,
    _start_2: f64,
    _end_3: f64,
    _name_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "directBlocks")
}

/// ```typescript
/// skipSpaces(source: string, index: number): number
/// ```
pub fn skip_spaces(_source_1: &str, _index_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "skipSpaces")
}

/// ```typescript
/// readQuoted(source: string, index: number): { value: string; end: number; start: number } | undefined
/// ```
pub fn read_quoted(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readQuoted")
}

/// ```typescript
/// resourceHeader(source: string, afterKeyword: number): { type: string; openBrace: number } | undefined
/// ```
pub fn resource_header(
    _source_1: &str,
    _after_keyword_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resourceHeader")
}

/// ```typescript
/// readLiteral(source: string, equalsOffset: number): RuntimeDeclaration | undefined
/// ```
pub fn read_literal(
    _source_1: &str,
    _equals_offset_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readLiteral")
}

/// ```typescript
/// collectDirectAttributes(source: string, masked: string, start: number, end: number, keys: ReadonlySet<string>, declarations: RuntimeDeclaration[]): void
/// ```
pub fn collect_direct_attributes(
    _source_1: &str,
    _masked_2: &str,
    _start_3: f64,
    _end_4: f64,
    _keys_5: &serde_json::Value,
    _declarations_6: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDirectAttributes")
}

/// ```typescript
/// platformOf(type: string): "aws" | "gcp" | undefined
/// ```
pub fn platform_of(_ts_type_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "platformOf")
}

/// ```typescript
/// collectBuildConfigAttributes(contents: string, masked: string, start: number, end: number, declarations: RuntimeDeclaration[]): void
/// ```
pub fn collect_build_config_attributes(
    _contents_1: &str,
    _masked_2: &str,
    _start_3: f64,
    _end_4: f64,
    _declarations_5: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectBuildConfigAttributes")
}

/// ```typescript
/// collectStackAttributes(contents: string, masked: string, start: number, end: number, declarations: RuntimeDeclaration[]): void
/// ```
pub fn collect_stack_attributes(
    _contents_1: &str,
    _masked_2: &str,
    _start_3: f64,
    _end_4: f64,
    _declarations_5: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectStackAttributes")
}

/// ```typescript
/// collectResourceAttributes(contents: string, masked: string, type: string, start: number, end: number, declarations: RuntimeDeclaration[]): void
/// ```
pub fn collect_resource_attributes(
    _contents_1: &str,
    _masked_2: &str,
    _ts_type_3: &str,
    _start_4: f64,
    _end_5: f64,
    _declarations_6: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectResourceAttributes")
}

/// ```typescript
/// parseTf(contents: string): RuntimeDeclaration[]
/// ```
pub fn parse_tf(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTf")
}
