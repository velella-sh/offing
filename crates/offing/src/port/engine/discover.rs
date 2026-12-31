//! Scaffold for `src/engine/discover.ts`.

const SOURCE: &str = "src/engine/discover.ts";

/// ```typescript
/// isSkippedScanDirectory(name: string): boolean
/// ```
pub fn is_skipped_scan_directory(_name_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSkippedScanDirectory")
}

/// ```typescript
/// errorCode(error: unknown): string | undefined
/// ```
pub fn error_code(_error_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "errorCode")
}

/// ```typescript
/// listCoverageFiles(root: string, walkLimit: number, fileSystem: ScanFileSystem): Promise<{ files: string[]; truncated: boolean }>
/// ```
pub fn list_coverage_files(
    _root_1: &str,
    _walk_limit_2: f64,
    _file_system_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "listCoverageFiles")
}

/// ```typescript
/// walk(directory: string, prefix: string): Promise<void>
/// ```
pub fn list_coverage_files_walk(_directory_1: &str, _prefix_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_97_18(left, right)
/// ```
pub fn list_coverage_files_walk_callback_97_18(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_18")
}

/// ```typescript
/// listRepositoryFiles(root: string, fileSystem: ScanFileSystem, excludedDirectory?: string): Promise<string[]>
/// ```
pub fn list_repository_files(
    _root_1: &str,
    _file_system_2: &serde_json::Value,
    _excluded_directory_3: Option<&str>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "listRepositoryFiles")
}

/// ```typescript
/// physicalPath(path: string)
/// ```
pub fn list_repository_files_physical_path(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "physicalPath")
}

/// ```typescript
/// callback_124_76()
/// ```
pub fn list_repository_files_physical_path_callback_124_76() -> crate::StubResult<serde_json::Value>
{
    crate::stub(SOURCE, "callback_124_76")
}

/// ```typescript
/// walk(directory: string, prefix: string): Promise<void>
/// ```
pub fn list_repository_files_walk(_directory_1: &str, _prefix_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_139_18(left, right)
/// ```
pub fn list_repository_files_walk_callback_139_18(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_18")
}

/// ```typescript
/// coverageInputs(detector: Detector): DetectorInputs | undefined
/// ```
pub fn coverage_inputs(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::DetectorInputs>> {
    crate::stub(SOURCE, "coverageInputs")
}

/// ```typescript
/// matchedViaFileNameOrDirectory(inputs: DetectorInputs, path: string): boolean
/// ```
pub fn matched_via_file_name_or_directory(
    _inputs_1: &crate::types::DetectorInputs,
    _path_2: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchedViaFileNameOrDirectory")
}

/// ```typescript
/// buildScanCoverage(root: string, detectors: readonly Detector[], unsupportedFiles: readonly string[], walkLimit = COVERAGE_WALK_LIMIT, fileSystem: ScanFileSystem = nodeFileSystem): Promise<ScanCoverage>
/// ```
pub fn build_scan_coverage(
    _root_1: &str,
    _detectors_2: &[serde_json::Value],
    _unsupported_files_3: &[String],
    _walk_limit_4: Option<&serde_json::Value>,
    _file_system_5: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanCoverage> {
    crate::stub(SOURCE, "buildScanCoverage")
}

/// ```typescript
/// callback_191_40(detector)
/// ```
pub fn build_scan_coverage_callback_191_40(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_191_40")
}

/// ```typescript
/// callback_199_52(left, right)
/// ```
pub fn build_scan_coverage_callback_199_52(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_52")
}

/// ```typescript
/// callback_202_48({ inputs })
/// ```
pub fn build_scan_coverage_callback_202_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_48")
}

/// ```typescript
/// callback_203_36(directory)
/// ```
pub fn build_scan_coverage_callback_202_48_callback_203_36(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_36")
}

/// ```typescript
/// callback_209_34(path)
/// ```
pub fn build_scan_coverage_callback_209_34(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_34")
}

/// ```typescript
/// callback_213_38(prefix)
/// ```
pub fn build_scan_coverage_callback_209_34_callback_213_38(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_38")
}

/// ```typescript
/// callback_220_33(left, right)
/// ```
pub fn build_scan_coverage_callback_220_33(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_33")
}

/// ```typescript
/// callback_221_36(left, right)
/// ```
pub fn build_scan_coverage_callback_221_36(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_36")
}

/// ```typescript
/// callback_222_59(left, right)
/// ```
pub fn build_scan_coverage_callback_222_59(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_59")
}

/// ```typescript
/// findRepositories(directory: string, fileSystem: ScanFileSystem = nodeFileSystem): Promise<string[]>
/// ```
pub fn find_repositories(
    _directory_1: &str,
    _file_system_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findRepositories")
}

/// ```typescript
/// callback_240_28(left, right)
/// ```
pub fn find_repositories_callback_240_28(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_240_28")
}
