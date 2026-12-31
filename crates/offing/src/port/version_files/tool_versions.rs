//! Scaffold for `src/version-files/tool-versions.ts`.

const SOURCE: &str = "src/version-files/tool-versions.ts";

/// ```typescript
/// parseToolVersionEntries(contents: string, options: ToolVersionsOptions = {}): ToolVersionEntry[]
/// ```
pub fn parse_tool_version_entries(
    _contents_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseToolVersionEntries")
}
