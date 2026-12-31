//! Scaffold for `src/cache-paths.ts`.

const SOURCE: &str = "src/cache-paths.ts";

/// ```typescript
/// defaultCacheDirectory(env: NodeJS.ProcessEnv = process.env, platform: NodeJS.Platform = process.platform, home: string = homedir()): string
/// ```
pub fn default_cache_directory(
    _env_1: Option<&serde_json::Value>,
    _platform_2: Option<&serde_json::Value>,
    _home_3: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "defaultCacheDirectory")
}

/// ```typescript
/// defaultScanCacheDirectory(env: NodeJS.ProcessEnv = process.env): string
/// ```
pub fn default_scan_cache_directory(
    _env_1: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "defaultScanCacheDirectory")
}

/// ```typescript
/// rootHash(root: string): string
/// ```
pub fn root_hash(_root_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rootHash")
}

/// ```typescript
/// scanManifestFile(directory: string, root: string): string
/// ```
pub fn scan_manifest_file(_directory_1: &str, _root_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scanManifestFile")
}

/// ```typescript
/// detectorManifestDirectory(directory: string, root: string): string
/// ```
pub fn detector_manifest_directory(_directory_1: &str, _root_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "detectorManifestDirectory")
}

/// ```typescript
/// detectorManifestFile(directory: string, root: string, detectorId: string): string
/// ```
pub fn detector_manifest_file(
    _directory_1: &str,
    _root_2: &str,
    _detector_id_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "detectorManifestFile")
}
