//! Scaffold for `src/forecast-tool/parse-python.ts`.

const SOURCE: &str = "src/forecast-tool/parse-python.ts";

/// ```typescript
/// minimumVersion(constraint: string): string | undefined
/// ```
pub fn minimum_version(_constraint_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "minimumVersion")
}

/// ```typescript
/// parseRequirements(contents: string, path = "requirements.txt"): Reference[]
/// ```
pub fn parse_requirements(
    _contents_1: &str,
    _path_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseRequirements")
}

/// ```typescript
/// parsePyproject(contents: string, path = "pyproject.toml"): Reference[]
/// ```
pub fn parse_pyproject(
    _contents_1: &str,
    _path_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePyproject")
}

/// ```typescript
/// callback_38_39({ name, constraint, line })
/// ```
pub fn parse_pyproject_callback_38_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_39")
}

/// ```typescript
/// callback_41_62({ value, line })
/// ```
pub fn parse_pyproject_callback_41_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_62")
}
