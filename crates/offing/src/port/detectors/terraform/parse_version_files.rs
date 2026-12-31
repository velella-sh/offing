//! Scaffold for `src/detectors/terraform/parse-version-files.ts`.

const SOURCE: &str = "src/detectors/terraform/parse-version-files.ts";

/// ```typescript
/// lines(contents: string): string[] | undefined
/// ```
pub fn lines(_contents_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "lines")
}

/// ```typescript
/// callback_31_39(line)
/// ```
pub fn lines_callback_31_39(_line_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_39")
}

/// ```typescript
/// withoutComment(line: string): string
/// ```
pub fn without_comment(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withoutComment")
}

/// ```typescript
/// parseTerraformVersionFile(contents: string): TerraformCliDeclaration[]
/// ```
pub fn parse_terraform_version_file(
    _contents_1: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTerraformVersionFile")
}

/// ```typescript
/// callback_45_15(raw, index)
/// ```
pub fn parse_terraform_version_file_callback_45_15(
    _raw_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_15")
}

/// ```typescript
/// parseToolVersionsTerraform(contents: string): TerraformCliDeclaration[]
/// ```
pub fn parse_tool_versions_terraform(
    _contents_1: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseToolVersionsTerraform")
}

/// ```typescript
/// callback_60_11({ tool })
/// ```
pub fn parse_tool_versions_terraform_callback_60_11(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_11")
}
