//! Scaffold for `src/reporters/junit.ts`.

const SOURCE: &str = "src/reporters/junit.ts";

/// ```typescript
/// escapeXml(value: string | number): string
/// ```
pub fn escape_xml(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeXml")
}

/// ```typescript
/// callback_8_26(character)
/// ```
pub fn escape_xml_callback_8_26(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_8_26")
}

/// ```typescript
/// renderJunit(result: ScanResult): string
/// ```
pub fn render_junit(_result_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderJunit")
}

/// ```typescript
/// callback_21_30(finding)
/// ```
pub fn render_junit_callback_21_30(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_30")
}

/// ```typescript
/// callback_28_30(source)
/// ```
pub fn render_junit_callback_21_30_callback_28_30(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_30")
}
