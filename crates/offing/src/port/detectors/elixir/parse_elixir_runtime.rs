//! Scaffold for `src/detectors/elixir/parse-elixir-runtime.ts`.

const SOURCE: &str = "src/detectors/elixir/parse-elixir-runtime.ts";

/// ```typescript
/// elixirVersion(value: string): string
/// ```
pub fn elixir_version(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "elixirVersion")
}

/// ```typescript
/// otpFromElixirPin(value: string): string | undefined
/// ```
pub fn otp_from_elixir_pin(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "otpFromElixirPin")
}

/// ```typescript
/// elixirDeclarations(value: string, line: number): ElixirRuntimeDeclaration[]
/// ```
pub fn elixir_declarations(
    _value_1: &str,
    _line_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "elixirDeclarations")
}

/// ```typescript
/// erlangDeclarations(value: string, line: number): ElixirRuntimeDeclaration[]
/// ```
pub fn erlang_declarations(
    _value_1: &str,
    _line_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "erlangDeclarations")
}

/// ```typescript
/// parseToolVersions(contents: string): ElixirRuntimeDeclaration[]
/// ```
pub fn parse_tool_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseToolVersions")
}

/// ```typescript
/// callback_63_25(version)
/// ```
pub fn parse_tool_versions_callback_63_25(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_25")
}

/// ```typescript
/// callback_69_25(version)
/// ```
pub fn parse_tool_versions_callback_69_25(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_25")
}
