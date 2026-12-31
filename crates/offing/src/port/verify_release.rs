//! Scaffold for `src/verify-release.ts`.

const SOURCE: &str = "src/verify-release.ts";

/// ```typescript
/// errorMessage(error: unknown): string
/// ```
pub fn error_message(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "errorMessage")
}

/// ```typescript
/// dataSection(readStatus: () => Promise<DataReport>): Promise<ReleaseVerification["data"]>
/// ```
pub fn data_section(_read_status_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dataSection")
}

/// ```typescript
/// verifyInstalledRelease(root: string = installedPackageRoot(), options: VerifyReleaseOptions = {}): Promise<ReleaseVerification>
/// ```
pub fn verify_installed_release(
    _root_1: Option<&str>,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyInstalledRelease")
}

/// ```typescript
/// plural(count: number, word: string): string
/// ```
pub fn plural(_count_1: f64, _word_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "plural")
}

/// ```typescript
/// renderReleaseVerification(result: ReleaseVerification): string
/// ```
pub fn render_release_verification(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderReleaseVerification")
}
