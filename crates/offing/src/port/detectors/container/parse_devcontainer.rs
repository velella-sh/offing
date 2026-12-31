//! Scaffold for `src/detectors/container/parse-devcontainer.ts`.

const SOURCE: &str = "src/detectors/container/parse-devcontainer.ts";

/// ```typescript
/// stringEnd(text: string, start: number): number
/// ```
pub fn string_end(_text_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "stringEnd")
}

/// ```typescript
/// lineCommentEnd(text: string, start: number): number
/// ```
pub fn line_comment_end(_text_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineCommentEnd")
}

/// ```typescript
/// blockCommentEnd(text: string, start: number): number
/// ```
pub fn block_comment_end(_text_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "blockCommentEnd")
}

/// ```typescript
/// blank(segment: string): string
/// ```
pub fn blank(_segment_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blank")
}

/// ```typescript
/// stripJsoncComments(text: string): string
/// ```
pub fn strip_jsonc_comments(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stripJsoncComments")
}

/// ```typescript
/// stripTrailingCommas(text: string): string
/// ```
pub fn strip_trailing_commas(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stripTrailingCommas")
}

/// ```typescript
/// imageLine(text: string): number
/// ```
pub fn image_line(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "imageLine")
}

/// ```typescript
/// callback_124_38(node)
/// ```
pub fn image_line_callback_124_38(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_38")
}

/// ```typescript
/// parseDevcontainer(contents: string): DevcontainerDeclaration[]
/// ```
pub fn parse_devcontainer(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseDevcontainer")
}
