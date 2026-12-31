//! Scaffold for `src/detectors/npm/project.ts`.

const SOURCE: &str = "src/detectors/npm/project.ts";

/// ```typescript
/// binaryBunLockReference(path: string): DetectorUnclassifiedReference
/// ```
pub fn binary_bun_lock_reference(
    _path_1: &str,
) -> crate::StubResult<crate::types::DetectorUnclassifiedReference> {
    crate::stub(SOURCE, "binaryBunLockReference")
}

/// ```typescript
/// loadNpmProject(root: string, directory: string, rootManifest: string | undefined, rootLock: LockData, unclassified: DetectorUnclassifiedReference[]): Promise<NpmProject | undefined>
/// ```
pub fn load_npm_project(
    _root_1: &str,
    _directory_2: &str,
    _root_manifest_3: Option<&str>,
    _root_lock_4: &serde_json::Value,
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "loadNpmProject")
}
