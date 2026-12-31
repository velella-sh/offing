//! Scaffold for `src/answer-check/extract.ts`.

const SOURCE: &str = "src/answer-check/extract.ts";

/// ```typescript
/// startsFence(literal: string, line: number, sections: string[], historical: boolean): Fence | undefined
/// ```
pub fn starts_fence(
    _literal_1: &str,
    _line_2: f64,
    _sections_3: &[String],
    _historical_4: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "startsFence")
}

/// ```typescript
/// fencedBlock(fence: Fence, closed: boolean): BlockData
/// ```
pub fn fenced_block(
    _fence_1: &serde_json::Value,
    _closed_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fencedBlock")
}

/// ```typescript
/// closesFence(line: string, marker: string): boolean
/// ```
pub fn closes_fence(_line_1: &str, _marker_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "closesFence")
}

/// ```typescript
/// inlineBlocks(content: string, line: number, sections: string[], historical: boolean): BlockData[]
/// ```
pub fn inline_blocks(
    _content_1: &str,
    _line_2: f64,
    _sections_3: &[String],
    _historical_4: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "inlineBlocks")
}

/// ```typescript
/// callback_59_62(match)
/// ```
pub fn inline_blocks_callback_59_62(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_62")
}

/// ```typescript
/// callback_62_44(snippet)
/// ```
pub fn inline_blocks_callback_62_44(
    _snippet_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_44")
}

/// ```typescript
/// read(line: string, number: number): BlockData[]
/// ```
pub fn document_reader_read(
    _line_1: &str,
    _number_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// callback_96_47(section)
/// ```
pub fn document_reader_read_callback_96_47(
    _section_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_47")
}

/// ```typescript
/// hidden(line: string): boolean
/// ```
pub fn document_reader_hidden(_line_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hidden")
}

/// ```typescript
/// finish(): BlockData[]
/// ```
pub fn document_reader_finish() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "finish")
}

/// ```typescript
/// extractAnswer(content: string): AnswerExtraction
/// ```
pub fn extract_answer(_content_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "extractAnswer")
}
