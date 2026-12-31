//! Scaffold for `src/detectors/dart/parse-fvm.ts`.

const SOURCE: &str = "src/detectors/dart/parse-fvm.ts";

/// ```typescript
/// parsePinnedVersion(contents: string, key: "flutter" | "flutterSdkVersion"): FvmFlutterDeclaration[]
/// ```
pub fn parse_pinned_version(
    _contents_1: &str,
    _key_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePinnedVersion")
}

/// ```typescript
/// parseFvmrc(contents: string): FvmFlutterDeclaration[]
/// ```
pub fn parse_fvmrc(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseFvmrc")
}

/// ```typescript
/// parseFvmConfigJson(contents: string): FvmFlutterDeclaration[]
/// ```
pub fn parse_fvm_config_json(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseFvmConfigJson")
}
