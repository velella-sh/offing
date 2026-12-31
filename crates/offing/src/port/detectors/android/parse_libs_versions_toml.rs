//! Scaffold for `src/detectors/android/parse-libs-versions-toml.ts`.

const SOURCE: &str = "src/detectors/android/parse-libs-versions-toml.ts";

/// ```typescript
/// stringsReadable(source: string): boolean
/// ```
pub fn strings_readable(_source_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "stringsReadable")
}

/// ```typescript
/// stripComment(line: string): string | undefined
/// ```
pub fn strip_comment(_line_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stripComment")
}

/// ```typescript
/// readVersionAssignment(line: string, lineNumber: number): AndroidVersionCatalogDeclaration | undefined
/// ```
pub fn read_version_assignment(
    _line_1: &str,
    _line_number_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readVersionAssignment")
}

/// ```typescript
/// collectVersionPins(contents: string): AndroidVersionCatalogDeclaration[] | undefined
/// ```
pub fn collect_version_pins(
    _contents_1: &str,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "collectVersionPins")
}

/// ```typescript
/// parseAndroidLibsVersionsToml(contents: string): AndroidVersionCatalogDeclaration[]
/// ```
pub fn parse_android_libs_versions_toml(
    _contents_1: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseAndroidLibsVersionsToml")
}

/// ```typescript
/// callback_154_21(left, right)
/// ```
pub fn parse_android_libs_versions_toml_callback_154_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_21")
}
