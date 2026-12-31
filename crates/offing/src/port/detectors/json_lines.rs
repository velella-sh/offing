//! Scaffold for `src/detectors/json-lines.ts`.

const SOURCE: &str = "src/detectors/json-lines.ts";

/// ```typescript
/// new(private readonly text: string, private readonly allowComments: boolean)
/// ```
pub fn json_reader_new(
    _text_1: &str,
    _allow_comments_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// readDocument(): JsonNode | undefined
/// ```
pub fn json_reader_read_document() -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readDocument")
}

/// ```typescript
/// fail(): never
/// ```
pub fn json_reader_fail() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fail")
}

/// ```typescript
/// skip(): void
/// ```
pub fn json_reader_skip() -> crate::StubResult<()> {
    crate::stub(SOURCE, "skip")
}

/// ```typescript
/// skipOne(): boolean
/// ```
pub fn json_reader_skip_one() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipOne")
}

/// ```typescript
/// skipLineComment(): boolean
/// ```
pub fn json_reader_skip_line_comment() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipLineComment")
}

/// ```typescript
/// skipBlockComment(): boolean
/// ```
pub fn json_reader_skip_block_comment() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipBlockComment")
}

/// ```typescript
/// readString(): string
/// ```
pub fn json_reader_read_string() -> crate::StubResult<String> {
    crate::stub(SOURCE, "readString")
}

/// ```typescript
/// readEscape(): string
/// ```
pub fn json_reader_read_escape() -> crate::StubResult<String> {
    crate::stub(SOURCE, "readEscape")
}

/// ```typescript
/// readValue(depth: number): JsonNode
/// ```
pub fn json_reader_read_value(_depth_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readValue")
}

/// ```typescript
/// nextOrClose(close: string): boolean
/// ```
pub fn json_reader_next_or_close(_close_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nextOrClose")
}

/// ```typescript
/// readObject(start: number, depth: number): JsonNode
/// ```
pub fn json_reader_read_object(
    _start_1: f64,
    _depth_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readObject")
}

/// ```typescript
/// readMember(depth: number): JsonMember
/// ```
pub fn json_reader_read_member(_depth_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readMember")
}

/// ```typescript
/// readArray(start: number, depth: number): JsonNode
/// ```
pub fn json_reader_read_array(
    _start_1: f64,
    _depth_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readArray")
}

/// ```typescript
/// readLiteral(start: number): JsonNode
/// ```
pub fn json_reader_read_literal(_start_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readLiteral")
}

/// ```typescript
/// readJsonLines(contents: string, options: ReadJsonLinesOptions): JsonNode | undefined
/// ```
pub fn read_json_lines(
    _contents_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readJsonLines")
}

/// ```typescript
/// member(node: JsonNode | undefined, key: string): JsonMember | undefined
/// ```
pub fn member(
    _node_1: Option<&serde_json::Value>,
    _key_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "member")
}

/// ```typescript
/// callback_209_43(entry)
/// ```
pub fn member_callback_209_43(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_43")
}
