//! Scaffold for `src/detectors/terraform/hcl.ts`.

const SOURCE: &str = "src/detectors/terraform/hcl.ts";

/// ```typescript
/// blank(text: string): string
/// ```
pub fn blank(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blank")
}

/// ```typescript
/// isHeredocStart(text: string, index: number): boolean
/// ```
pub fn is_heredoc_start(_text_1: &str, _index_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isHeredocStart")
}

/// ```typescript
/// heredocEnd(text: string, index: number): number | undefined
/// ```
pub fn heredoc_end(_text_1: &str, _index_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "heredocEnd")
}

/// ```typescript
/// maskBlockComment(source: string, index: number): MaskStep | undefined
/// ```
pub fn mask_block_comment(
    _source_1: &str,
    _index_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskBlockComment")
}

/// ```typescript
/// maskLineComment(source: string, index: number): MaskStep
/// ```
pub fn mask_line_comment(_source_1: &str, _index_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "maskLineComment")
}

/// ```typescript
/// maskHeredoc(source: string, index: number): MaskStep | undefined
/// ```
pub fn mask_heredoc(
    _source_1: &str,
    _index_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskHeredoc")
}

/// ```typescript
/// maskString(source: string, index: number): MaskStep | undefined
/// ```
pub fn mask_string(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskString")
}

/// ```typescript
/// maskStep(source: string, index: number): MaskStep | undefined
/// ```
pub fn mask_step(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskStep")
}

/// ```typescript
/// maskHcl(source: string): string | undefined
/// ```
pub fn mask_hcl(_source_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "maskHcl")
}

/// ```typescript
/// prepareHcl(contents: string): HclSource | undefined
/// ```
pub fn prepare_hcl(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "prepareHcl")
}

/// ```typescript
/// callback_127_10(line)
/// ```
pub fn prepare_hcl_callback_127_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_10")
}

/// ```typescript
/// lineAt(text: string, offset: number): number
/// ```
pub fn line_at(_text_1: &str, _offset_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// closingBrace(masked: string, openBrace: number): number | undefined
/// ```
pub fn closing_brace(_masked_1: &str, _open_brace_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "closingBrace")
}

/// ```typescript
/// atLineStart(masked: string, index: number, start: number): boolean
/// ```
pub fn at_line_start(_masked_1: &str, _index_2: f64, _start_3: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "atLineStart")
}

/// ```typescript
/// directChildren<T>(masked: string, start: number, end: number, match: (index: number) => { value: T; next: number } | undefined): T[]
/// ```
pub fn direct_children(
    _masked_1: &str,
    _start_2: f64,
    _end_3: f64,
    _ts_match_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "directChildren")
}

/// ```typescript
/// directBlocks(hcl: HclSource, start: number, end: number): HclBlock[]
/// ```
pub fn direct_blocks(
    _hcl_1: &serde_json::Value,
    _start_2: f64,
    _end_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "directBlocks")
}

/// ```typescript
/// callback_196_49(index)
/// ```
pub fn direct_blocks_callback_196_49(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_196_49")
}

/// ```typescript
/// stringAttributes(hcl: HclSource, start: number, end: number): Array<{ name: string; value: string; line: number }>
/// ```
pub fn string_attributes(
    _hcl_1: &serde_json::Value,
    _start_2: f64,
    _end_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stringAttributes")
}

/// ```typescript
/// callback_220_49(index)
/// ```
pub fn string_attributes_callback_220_49(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_49")
}

/// ```typescript
/// isPlainLiteral(value: string): boolean
/// ```
pub fn is_plain_literal(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPlainLiteral")
}

/// ```typescript
/// quotedAttribute(hcl: HclSource, name: string, equals: number, stop: number): { value: HclAttributeValue; next: number } | undefined
/// ```
pub fn quoted_attribute(
    _hcl_1: &serde_json::Value,
    _name_2: &str,
    _equals_3: f64,
    _stop_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "quotedAttribute")
}

/// ```typescript
/// attributeAt(hcl: HclSource, index: number, end: number): { value: HclAttributeValue; next: number } | undefined
/// ```
pub fn attribute_at(
    _hcl_1: &serde_json::Value,
    _index_2: f64,
    _end_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "attributeAt")
}

/// ```typescript
/// attributeValues(hcl: HclSource, start: number, end: number): HclAttributeValue[]
/// ```
pub fn attribute_values(
    _hcl_1: &serde_json::Value,
    _start_2: f64,
    _end_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "attributeValues")
}

/// ```typescript
/// callback_306_49(index)
/// ```
pub fn attribute_values_callback_306_49(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_306_49")
}
