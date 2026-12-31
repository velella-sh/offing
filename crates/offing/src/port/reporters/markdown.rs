//! Scaffold for `src/reporters/markdown.ts`.

const SOURCE: &str = "src/reporters/markdown.ts";

/// ```typescript
/// markdownSource(source: { title: string; url: string }): string
/// ```
pub fn markdown_source(_source_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "markdownSource")
}

/// ```typescript
/// callback_22_7(character)
/// ```
pub fn markdown_source_callback_22_7(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_7")
}

/// ```typescript
/// packageSection(findings: ScanResult["findings"]): string[]
/// ```
pub fn package_section(_findings_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "packageSection")
}

/// ```typescript
/// callback_34_27(group)
/// ```
pub fn package_section_callback_34_27(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_27")
}

/// ```typescript
/// callback_35_49(finding)
/// ```
pub fn package_section_callback_34_27_callback_35_49(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_49")
}

/// ```typescript
/// callback_36_39(finding)
/// ```
pub fn package_section_callback_34_27_callback_36_39(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_39")
}

/// ```typescript
/// renderMarkdown(result: ScanResult, options: ReporterOptions = {}): string
/// ```
pub fn render_markdown(
    _result_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderMarkdown")
}

/// ```typescript
/// callback_68_22(finding)
/// ```
pub fn render_markdown_callback_68_22(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_22")
}

/// ```typescript
/// callback_90_62(diagnostic)
/// ```
pub fn render_markdown_callback_90_62(
    _diagnostic_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_62")
}
