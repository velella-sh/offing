//! Scaffold for `src/detectors/ruby/parse-ruby-runtime.ts`.

const SOURCE: &str = "src/detectors/ruby/parse-ruby-runtime.ts";

/// ```typescript
/// parseRubyVersion(contents: string): RubyRuntimeDeclaration[]
/// ```
pub fn parse_ruby_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseRubyVersion")
}

/// ```typescript
/// parseToolVersions(contents: string): RubyRuntimeDeclaration[]
/// ```
pub fn parse_tool_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseToolVersions")
}

/// ```typescript
/// callback_49_13({ tool, versions })
/// ```
pub fn parse_tool_versions_callback_49_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_13")
}

/// ```typescript
/// callback_49_71(value)
/// ```
pub fn parse_tool_versions_callback_49_13_callback_49_71(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_71")
}

/// ```typescript
/// callback_50_14({ versions, line })
/// ```
pub fn parse_tool_versions_callback_50_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_14")
}

/// ```typescript
/// callback_50_51(value)
/// ```
pub fn parse_tool_versions_callback_50_14_callback_50_51(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_51")
}
