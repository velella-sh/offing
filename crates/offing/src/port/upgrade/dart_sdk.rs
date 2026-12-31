//! Scaffold for `src/upgrade/dart-sdk.ts`.

const SOURCE: &str = "src/upgrade/dart-sdk.ts";

/// ```typescript
/// versionOf(major: number, minor: number, patch: number, prerelease: string[] = []): DartVersion
/// ```
pub fn version_of(
    _major_1: f64,
    _minor_2: f64,
    _patch_3: f64,
    _prerelease_4: Option<&[String]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "versionOf")
}

/// ```typescript
/// parseVersion(text: string): DartVersion | undefined
/// ```
pub fn parse_version(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseVersion")
}

/// ```typescript
/// parseTargetVersion(text: string): { text: string; version: DartVersion } | undefined
/// ```
pub fn parse_target_version(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseTargetVersion")
}

/// ```typescript
/// compareVersions(left: DartVersion, right: DartVersion): number
/// ```
pub fn compare_versions(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareVersions")
}

/// ```typescript
/// comparePrerelease(left: readonly string[], right: readonly string[]): number
/// ```
pub fn compare_prerelease(_left_1: &[String], _right_2: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "comparePrerelease")
}

/// ```typescript
/// comparePrereleaseIdentifier(left: string | undefined, right: string | undefined): number
/// ```
pub fn compare_prerelease_identifier(
    _left_1: Option<&str>,
    _right_2: Option<&str>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "comparePrereleaseIdentifier")
}

/// ```typescript
/// caretUpper(version: DartVersion): DartVersion
/// ```
pub fn caret_upper(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "caretUpper")
}

/// ```typescript
/// matchesDartConstraint(version: string, constraint: string): boolean
/// ```
pub fn matches_dart_constraint(_version_1: &str, _constraint_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesDartConstraint")
}

/// ```typescript
/// callback_109_22(term)
/// ```
pub fn matches_dart_constraint_callback_109_22(
    _term_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_22")
}

/// ```typescript
/// bound(kind: (typeof versions)[Runtime]["kind"], contents: string | undefined): { value: string; line: number } | undefined
/// ```
pub fn bound(
    _kind_1: &serde_json::Value,
    _contents_2: Option<&str>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "bound")
}

/// ```typescript
/// lockBound(kind: (typeof versions)[Runtime]["kind"], contents: string): { value: string; line: number } | undefined
/// ```
pub fn lock_bound(
    _kind_1: &serde_json::Value,
    _contents_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lockBound")
}

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn dart_sdk_analyzer_applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget): Promise<UpgradeIssue[]>
/// ```
pub fn dart_sdk_analyzer_analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}
