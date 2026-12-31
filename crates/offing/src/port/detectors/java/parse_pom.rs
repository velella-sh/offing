//! Scaffold for `src/detectors/java/parse-pom.ts`.

const SOURCE: &str = "src/detectors/java/parse-pom.ts";

/// ```typescript
/// pluginDeclarations(project: XmlElement): PomDeclaration[]
/// ```
pub fn plugin_declarations(
    _project_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pluginDeclarations")
}

/// ```typescript
/// dependencyDeclarations(project: XmlElement): PomDeclaration[]
/// ```
pub fn dependency_declarations(
    _project_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dependencyDeclarations")
}

/// ```typescript
/// callback_61_44(part)
/// ```
pub fn dependency_declarations_callback_61_44(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_44")
}

/// ```typescript
/// parsePom(contents: string): PomDeclaration[]
/// ```
pub fn parse_pom(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePom")
}

/// ```typescript
/// callback_90_23(left, right)
/// ```
pub fn parse_pom_callback_90_23(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_23")
}
