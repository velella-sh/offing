//! Scaffold for `src/detectors/php/parse-composer-json.ts`.

const SOURCE: &str = "src/detectors/php/parse-composer-json.ts";

/// ```typescript
/// isComposerPackageName(key: string): boolean
/// ```
pub fn is_composer_package_name(_key_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComposerPackageName")
}

/// ```typescript
/// literalConstraint(node: JsonNode | undefined): { value: string; line: number } | undefined
/// ```
pub fn literal_constraint(
    _node_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "literalConstraint")
}

/// ```typescript
/// packagesFrom(section: JsonNode | undefined, dev: boolean): ComposerPackageDeclaration[]
/// ```
pub fn packages_from(
    _section_1: Option<&serde_json::Value>,
    _dev_2: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packagesFrom")
}

/// ```typescript
/// parseComposerJson(contents: string): ComposerJsonDeclaration[]
/// ```
pub fn parse_composer_json(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseComposerJson")
}
