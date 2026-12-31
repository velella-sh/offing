//! Scaffold for `src/receipt-markdown.ts`.

const SOURCE: &str = "src/receipt-markdown.ts";

/// ```typescript
/// escapeMarkdown(value: string | number): string
/// ```
pub fn escape_markdown(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeMarkdown")
}

/// ```typescript
/// callback_47_10(line)
/// ```
pub fn escape_markdown_callback_47_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_10")
}

/// ```typescript
/// callback_47_66(character)
/// ```
pub fn escape_markdown_callback_47_10_callback_47_66(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_66")
}

/// ```typescript
/// displayPath(path: string): string
/// ```
pub fn display_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "displayPath")
}

/// ```typescript
/// locationOf(finding: ReceiptFinding): string
/// ```
pub fn location_of(_finding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "locationOf")
}

/// ```typescript
/// receiptVerdict(receipt: Receipt): ReceiptVerdict
/// ```
pub fn receipt_verdict(_receipt_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "receiptVerdict")
}

/// ```typescript
/// codeSpan(text: string): string
/// ```
pub fn code_span(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "codeSpan")
}

/// ```typescript
/// callback_78_64(run)
/// ```
pub fn code_span_callback_78_64(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_64")
}

/// ```typescript
/// findingRows(findings: ReceiptFinding[]): string[]
/// ```
pub fn finding_rows(_findings_1: &[serde_json::Value]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findingRows")
}

/// ```typescript
/// callback_86_5(finding)
/// ```
pub fn finding_rows_callback_86_5(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_5")
}

/// ```typescript
/// findingSection(title: string, findings: ReceiptFinding[]): string[]
/// ```
pub fn finding_section(
    _title_1: &str,
    _findings_2: &[serde_json::Value],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findingSection")
}

/// ```typescript
/// commandsSection(commands: Receipt["commands"]): string[]
/// ```
pub fn commands_section(_commands_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "commandsSection")
}

/// ```typescript
/// callback_115_29(item)
/// ```
pub fn commands_section_callback_115_29(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_29")
}

/// ```typescript
/// callback_117_64(run)
/// ```
pub fn commands_section_callback_117_64(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_117_64")
}

/// ```typescript
/// renderReceiptMarkdown(receipt: Receipt, options: ReceiptMarkdownOptions = {}): string
/// ```
pub fn render_receipt_markdown(
    _receipt_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderReceiptMarkdown")
}
