//! Scaffold for `src/detectors/java/parse-pins.ts`.

const SOURCE: &str = "src/detectors/java/parse-pins.ts";

/// ```typescript
/// logicalLines(contents: string): Array<{ text: string; line: number }>
/// ```
pub fn logical_lines(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "logicalLines")
}

/// ```typescript
/// callback_25_10(value, index)
/// ```
pub fn logical_lines_callback_25_10(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_10")
}

/// ```typescript
/// callback_26_13({ text })
/// ```
pub fn logical_lines_callback_26_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_13")
}

/// ```typescript
/// parseJavaVersion(contents: string): PinDeclaration[]
/// ```
pub fn parse_java_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseJavaVersion")
}

/// ```typescript
/// parseSdkmanrc(contents: string): PinDeclaration[]
/// ```
pub fn parse_sdkmanrc(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseSdkmanrc")
}

/// ```typescript
/// parseToolVersions(contents: string): PinDeclaration[]
/// ```
pub fn parse_tool_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseToolVersions")
}
