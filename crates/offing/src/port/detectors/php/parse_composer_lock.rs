//! Scaffold for `src/detectors/php/parse-composer-lock.ts`.

const SOURCE: &str = "src/detectors/php/parse-composer-lock.ts";

/// ```typescript
/// isComposerPackageName(key: string): boolean
/// ```
pub fn is_composer_package_name(_key_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isComposerPackageName")
}

/// ```typescript
/// literalVersion(node: JsonNode | undefined): { value: string; line: number } | undefined
/// ```
pub fn literal_version(
    _node_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "literalVersion")
}

/// ```typescript
/// abandonedFrom(node: JsonNode | undefined): { abandoned: false | true | string; abandonedLine: number } | undefined
/// ```
pub fn abandoned_from(
    _node_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "abandonedFrom")
}

/// ```typescript
/// packagesFrom(section: JsonNode | undefined, dev: boolean): ComposerLockedPackage[]
/// ```
pub fn packages_from(
    _section_1: Option<&serde_json::Value>,
    _dev_2: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packagesFrom")
}

/// ```typescript
/// parseComposerLock(contents: string): ComposerLockDeclaration[]
/// ```
pub fn parse_composer_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseComposerLock")
}
