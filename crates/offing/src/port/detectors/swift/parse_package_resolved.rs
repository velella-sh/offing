//! Scaffold for `src/detectors/swift/parse-package-resolved.ts`.

const SOURCE: &str = "src/detectors/swift/parse-package-resolved.ts";

/// ```typescript
/// parsePackageResolved(contents: string): PackageResolvedPin[]
/// ```
pub fn parse_package_resolved(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePackageResolved")
}
