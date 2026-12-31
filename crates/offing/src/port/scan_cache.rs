//! Scaffold for `src/scan-cache.ts`.

const SOURCE: &str = "src/scan-cache.ts";

/// ```typescript
/// computeFileHash(content: string | Uint8Array): string
/// ```
pub fn compute_file_hash(_content_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "computeFileHash")
}

/// ```typescript
/// computeCacheKey(input: ScanCacheKeyInput): string
/// ```
pub fn compute_cache_key(_input_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "computeCacheKey")
}

/// ```typescript
/// new(directory: string = defaultScanCacheDirectory(), fileSystem: ScanFileSystem = nodeFileSystem)
/// ```
pub fn scan_cache_new(
    _directory_1: Option<&str>,
    _file_system_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// entryPath(key: string): string
/// ```
pub fn scan_cache_entry_path(_key_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "entryPath")
}

/// ```typescript
/// manifestPath(root: string, detectorId: string): string
/// ```
pub fn scan_cache_manifest_path(_root_1: &str, _detector_id_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "manifestPath")
}

/// ```typescript
/// scanManifestPath(root: string): string
/// ```
pub fn scan_cache_scan_manifest_path(_root_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scanManifestPath")
}

/// ```typescript
/// get(input: ScanCacheKeyInput): Promise<ScanCacheEntry | undefined>
/// ```
pub fn scan_cache_get(
    _input_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "get")
}

/// ```typescript
/// set(entry: ScanCacheEntry): Promise<void>
/// ```
pub fn scan_cache_set(_entry_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "set")
}

/// ```typescript
/// invalidate(input: ScanCacheKeyInput): Promise<void>
/// ```
pub fn scan_cache_invalidate(_input_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "invalidate")
}

/// ```typescript
/// callback_136_46()
/// ```
pub fn scan_cache_invalidate_callback_136_46() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_46")
}

/// ```typescript
/// getDetectorManifest(root: string, detectorId: string, detectorVersion: string, dataVersion: string): Promise<DetectorManifest | undefined>
/// ```
pub fn scan_cache_get_detector_manifest(
    _root_1: &str,
    _detector_id_2: &str,
    _detector_version_3: &str,
    _data_version_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "getDetectorManifest")
}

/// ```typescript
/// setDetectorManifest(root: string, manifest: DetectorManifest): Promise<void>
/// ```
pub fn scan_cache_set_detector_manifest(
    _root_1: &str,
    _manifest_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setDetectorManifest")
}

/// ```typescript
/// getScanManifest(root: string): Promise<ScanManifest | undefined>
/// ```
pub fn scan_cache_get_scan_manifest(_root_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "getScanManifest")
}

/// ```typescript
/// setScanManifest(manifest: ScanManifest): Promise<void>
/// ```
pub fn scan_cache_set_scan_manifest(_manifest_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setScanManifest")
}

/// ```typescript
/// clear(): Promise<void>
/// ```
pub fn scan_cache_clear() -> crate::StubResult<()> {
    crate::stub(SOURCE, "clear")
}

/// ```typescript
/// callback_216_56()
/// ```
pub fn scan_cache_clear_callback_216_56() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_216_56")
}
