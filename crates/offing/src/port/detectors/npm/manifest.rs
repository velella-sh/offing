//! Scaffold for `src/detectors/npm/manifest.ts`.

const SOURCE: &str = "src/detectors/npm/manifest.ts";

/// ```typescript
/// parsePackageManifest(contents: string): PackageManifest
/// ```
pub fn parse_package_manifest(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parsePackageManifest")
}

/// ```typescript
/// declaredDependencies(manifest: PackageManifest): Map<string, { range: string; section: string }>
/// ```
pub fn declared_dependencies(
    _manifest_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declaredDependencies")
}

/// ```typescript
/// declarationLine(contents: string, section: string, name: string): number
/// ```
pub fn declaration_line(
    _contents_1: &str,
    _section_2: &str,
    _name_3: &str,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "declarationLine")
}

/// ```typescript
/// declarationOffset(contents: string, section: string, name: string): number | undefined
/// ```
pub fn declaration_offset(
    _contents_1: &str,
    _section_2: &str,
    _name_3: &str,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "declarationOffset")
}
