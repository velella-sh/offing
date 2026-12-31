//! Scaffold for `src/detectors/dotnet/parse-packages-lock.ts`.

const SOURCE: &str = "src/detectors/dotnet/parse-packages-lock.ts";

/// ```typescript
/// parsePackagesLock(contents: string): LockedPackage[]
/// ```
pub fn parse_packages_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsePackagesLock")
}
