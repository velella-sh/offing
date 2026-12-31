//! Scaffold for `src/detectors/github-actions-reference.ts`.

const SOURCE: &str = "src/detectors/github-actions-reference.ts";

/// ```typescript
/// commentVersion(comment: string | undefined): string | undefined
/// ```
pub fn comment_version(_comment_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "commentVersion")
}

/// ```typescript
/// withCommentVersion(comment: string, version: string): string
/// ```
pub fn with_comment_version(_comment_1: &str, _version_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "withCommentVersion")
}

/// ```typescript
/// resolveReference(ref: string, comment: string | undefined, versions: ReadonlyMap<string, string> | undefined): ResolvedReference | undefined
/// ```
pub fn resolve_reference(
    _ts_ref_1: &str,
    _comment_2: Option<&str>,
    _versions_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resolveReference")
}
