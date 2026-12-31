//! Scaffold for `src/detectors/java/xml.ts`.

const SOURCE: &str = "src/detectors/java/xml.ts";

/// ```typescript
/// advance(state: XmlState, to: number): void
/// ```
pub fn advance(_state_1: &serde_json::Value, _to_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "advance")
}

/// ```typescript
/// readText(state: XmlState, open: number): boolean
/// ```
pub fn read_text(_state_1: &serde_json::Value, _open_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// readComment(state: XmlState): boolean
/// ```
pub fn read_comment(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readComment")
}

/// ```typescript
/// readCdata(state: XmlState): boolean
/// ```
pub fn read_cdata(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readCdata")
}

/// ```typescript
/// readProcessingInstruction(state: XmlState): boolean
/// ```
pub fn read_processing_instruction(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readProcessingInstruction")
}

/// ```typescript
/// readCloseTag(state: XmlState): boolean
/// ```
pub fn read_close_tag(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readCloseTag")
}

/// ```typescript
/// readStartTag(state: XmlState): boolean
/// ```
pub fn read_start_tag(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readStartTag")
}

/// ```typescript
/// readMarkup(state: XmlState): boolean
/// ```
pub fn read_markup(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readMarkup")
}

/// ```typescript
/// parseXml(contents: string): XmlElement | undefined
/// ```
pub fn parse_xml(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseXml")
}

/// ```typescript
/// tagEnd(text: string, from: number): number
/// ```
pub fn tag_end(_text_1: &str, _from_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "tagEnd")
}

/// ```typescript
/// countNewlines(value: string): number
/// ```
pub fn count_newlines(_value_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "countNewlines")
}

/// ```typescript
/// child(element: XmlElement, name: string): XmlElement | undefined
/// ```
pub fn child(
    _element_1: &serde_json::Value,
    _name_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// callback_168_32(candidate)
/// ```
pub fn child_callback_168_32(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_32")
}

/// ```typescript
/// children(element: XmlElement, name: string): XmlElement[]
/// ```
pub fn children(
    _element_1: &serde_json::Value,
    _name_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "children")
}

/// ```typescript
/// callback_173_34(candidate)
/// ```
pub fn children_callback_173_34(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_34")
}
