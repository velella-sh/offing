//! Scaffold for `src/lsp/diagnostics.ts`.

const SOURCE: &str = "src/lsp/diagnostics.ts";

/// ```typescript
/// diagnosticFor(text: string, finding: Finding): LspDiagnostic
/// ```
pub fn diagnostic_for(
    _text_1: &str,
    _finding_2: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diagnosticFor")
}

/// ```typescript
/// documentRange(text: string): LspRange
/// ```
pub fn document_range(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "documentRange")
}

/// ```typescript
/// positionInRange(position: { line: number; character: number }, range: LspRange): boolean
/// ```
pub fn position_in_range(
    _position_1: &serde_json::Value,
    _range_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "positionInRange")
}

/// ```typescript
/// rangesOverlap(left: LspRange, right: LspRange): boolean
/// ```
pub fn ranges_overlap(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "rangesOverlap")
}

/// ```typescript
/// hoverMarkdown(finding: Finding, range: LspRange): string
/// ```
pub fn hover_markdown(
    _finding_1: &crate::types::Finding,
    _range_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "hoverMarkdown")
}

/// ```typescript
/// explainMessage(finding: Finding): string
/// ```
pub fn explain_message(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "explainMessage")
}

/// ```typescript
/// callback_94_36(source)
/// ```
pub fn explain_message_callback_94_36(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_36")
}

/// ```typescript
/// firstSourceUrl(finding: Finding): string | undefined
/// ```
pub fn first_source_url(_finding_1: &crate::types::Finding) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "firstSourceUrl")
}

/// ```typescript
/// callback_100_30(source)
/// ```
pub fn first_source_url_callback_100_30(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_30")
}

/// ```typescript
/// normalizePath(path: string): string
/// ```
pub fn normalize_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizePath")
}

/// ```typescript
/// isHttpUrl(value: unknown): value is string
/// ```
pub fn is_http_url(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isHttpUrl")
}

/// ```typescript
/// findingRange(finding: Finding, text: string): LspRange
/// ```
pub fn finding_range(
    _finding_1: &crate::types::Finding,
    _text_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findingRange")
}

/// ```typescript
/// clamp(value: number, minimum: number, maximum: number): number
/// ```
pub fn clamp(_value_1: f64, _minimum_2: f64, _maximum_3: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "clamp")
}
