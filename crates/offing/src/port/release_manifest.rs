//! Scaffold for `src/release-manifest.ts`.

const SOURCE: &str = "src/release-manifest.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn release_manifest_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// installedPackageRoot(): string
/// ```
pub fn installed_package_root() -> crate::StubResult<String> {
    crate::stub(SOURCE, "installedPackageRoot")
}

/// ```typescript
/// isObject(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObject")
}

/// ```typescript
/// sha256Hex(bytes: Uint8Array): string
/// ```
pub fn sha256_hex(_bytes_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "sha256Hex")
}

/// ```typescript
/// errorMessage(error: unknown): string
/// ```
pub fn error_message(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "errorMessage")
}

/// ```typescript
/// isMissingFile(error: unknown): boolean
/// ```
pub fn is_missing_file(_error_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isMissingFile")
}

/// ```typescript
/// safeRelativePath(path: string): boolean
/// ```
pub fn safe_relative_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "safeRelativePath")
}

/// ```typescript
/// callback_71_32(segment)
/// ```
pub fn safe_relative_path_callback_71_32(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_32")
}

/// ```typescript
/// insideRoot(root: string, path: string): string
/// ```
pub fn inside_root(_root_1: &str, _path_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "insideRoot")
}

/// ```typescript
/// readPackageNameAndVersion(root: string): Promise<{ name: string; version: string }>
/// ```
pub fn read_package_name_and_version(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readPackageNameAndVersion")
}

/// ```typescript
/// parseManifestFile(entry: unknown): ReleaseManifestFile
/// ```
pub fn parse_manifest_file(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseManifestFile")
}

/// ```typescript
/// parseReleaseManifest(text: string): ReleaseManifest
/// ```
pub fn parse_release_manifest(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseReleaseManifest")
}

/// ```typescript
/// readReleaseManifestBytes(root: string): Promise<Uint8Array | undefined>
/// ```
pub fn read_release_manifest_bytes(_root_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readReleaseManifestBytes")
}

/// ```typescript
/// verifyReleaseManifest(root: string): Promise<ReleaseManifestVerification | undefined>
/// ```
pub fn verify_release_manifest(_root_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "verifyReleaseManifest")
}

/// ```typescript
/// callback_159_59(error: unknown)
/// ```
pub fn verify_release_manifest_callback_159_59(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_59")
}

/// ```typescript
/// callback_184_41()
/// ```
pub fn verify_release_manifest_callback_184_41() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_41")
}

/// ```typescript
/// verifyWithReleasePolicy(bytes, signatureJson)
/// ```
pub fn verify_with_release_policy(
    _bytes_1: &serde_json::Value,
    _signature_json_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyWithReleasePolicy")
}

/// ```typescript
/// verifyReleaseSignature(root: string, verify: ReleaseSignatureVerifier = verifyWithReleasePolicy): Promise<ReleaseSignatureCheck>
/// ```
pub fn verify_release_signature(
    _root_1: &str,
    _verify_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyReleaseSignature")
}

/// ```typescript
/// buildReleaseManifest(root: string, paths: readonly string[]): Promise<ReleaseManifest>
/// ```
pub fn build_release_manifest(
    _root_1: &str,
    _paths_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildReleaseManifest")
}

/// ```typescript
/// callback_241_47(left, right)
/// ```
pub fn build_release_manifest_callback_241_47(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_241_47")
}

/// ```typescript
/// writeReleaseManifest(root: string, paths: readonly string[]): Promise<string>
/// ```
pub fn write_release_manifest(_root_1: &str, _paths_2: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "writeReleaseManifest")
}
