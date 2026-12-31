//! Scaffold for `src/engine/index.ts`.

const SOURCE: &str = "src/engine/index.ts";

/// ```typescript
/// scanSetup(options: ScanOptions): { fileSystem: ScanFileSystem; scanCache: ScanCache }
/// ```
pub fn scan_setup(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanSetup")
}

/// ```typescript
/// fileHashReader(root: string, fileSystem: ScanFileSystem): (relPath: string) => Promise<string>
/// ```
pub fn file_hash_reader(
    _root_1: &str,
    _file_system_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fileHashReader")
}

/// ```typescript
/// callback_73_10(relPath)
/// ```
pub fn file_hash_reader_callback_73_10(
    _rel_path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_10")
}

/// ```typescript
/// callback_81_22()
/// ```
pub fn file_hash_reader_callback_73_10_callback_81_22() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_22")
}

/// ```typescript
/// activeScanData(detectors: readonly Detector[], scannedAt: Date): Promise<ActiveScanData>
/// ```
pub fn active_scan_data(
    _detectors_1: &[serde_json::Value],
    _scanned_at_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "activeScanData")
}

/// ```typescript
/// recordScanManifest(scanCache: ScanCache, root: string, scannedAt: string, detectors: readonly Detector[], dataVersion: string): Promise<void>
/// ```
pub fn record_scan_manifest(
    _scan_cache_1: &serde_json::Value,
    _root_2: &str,
    _scanned_at_3: &str,
    _detectors_4: &[serde_json::Value],
    _data_version_5: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "recordScanManifest")
}

/// ```typescript
/// resolveAnalyses(detectors: readonly Detector[], analyses: readonly DetectorResult[]): Promise<{ findings: Finding[]; references: UnclassifiedReference[] }>
/// ```
pub fn resolve_analyses(
    _detectors_1: &[serde_json::Value],
    _analyses_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveAnalyses")
}

/// ```typescript
/// callback_140_26(analysis)
/// ```
pub fn resolve_analyses_callback_140_26(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_26")
}

/// ```typescript
/// callback_144_49(analysis)
/// ```
pub fn resolve_analyses_callback_144_49(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_49")
}

/// ```typescript
/// scanDetectorSignatures(detectors: readonly Detector[], dataVersion: string): Record<string, string>
/// ```
pub fn scan_detector_signatures(
    _detectors_1: &[serde_json::Value],
    _data_version_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanDetectorSignatures")
}

/// ```typescript
/// callback_149_43(detector)
/// ```
pub fn scan_detector_signatures_callback_149_43(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_43")
}

/// ```typescript
/// scanWorkspace(root: string, options: ScanOptions)
/// ```
pub fn scan_workspace(
    _root_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanWorkspace")
}

/// ```typescript
/// analyzeRepository(workspace: ReturnType<typeof scanWorkspace>, detectors: readonly Detector[], dataVersion: string)
/// ```
pub fn analyze_repository(
    _workspace_1: &serde_json::Value,
    _detectors_2: &[serde_json::Value],
    _data_version_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeRepository")
}

/// ```typescript
/// applyRepositorySettings(root: string, findings: readonly Finding[], settings?: ScanOptions["repositorySettings"], scannedAt: string = new Date().toISOString()): Promise<Finding[]>
/// ```
pub fn apply_repository_settings(
    _root_1: &str,
    _findings_2: &[crate::types::Finding],
    _settings_3: Option<&serde_json::Value>,
    _scanned_at_4: Option<&str>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "applyRepositorySettings")
}

/// ```typescript
/// callback_200_60()
/// ```
pub fn apply_repository_settings_callback_200_60() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_60")
}

/// ```typescript
/// scanRepositoryFindings(root: string, detectors: readonly Detector[]): Promise<Pick<ScanResult, "findings">>
/// ```
pub fn scan_repository_findings(
    _root_1: &str,
    _detectors_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanRepositoryFindings")
}

/// ```typescript
/// callback_213_50(analysis)
/// ```
pub fn scan_repository_findings_callback_213_50(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_50")
}

/// ```typescript
/// cachedRepositoryFindings(root: string, detectors: readonly Detector[], cache: ScanCache, scannedAt: string, dataVersion: string): Promise<Finding[] | undefined>
/// ```
pub fn cached_repository_findings(
    _root_1: &str,
    _detectors_2: &[serde_json::Value],
    _cache_3: &serde_json::Value,
    _scanned_at_4: &str,
    _data_version_5: &str,
) -> crate::StubResult<Option<Vec<crate::types::Finding>>> {
    crate::stub(SOURCE, "cachedRepositoryFindings")
}

/// ```typescript
/// callback_234_91({ findings })
/// ```
pub fn cached_repository_findings_callback_234_91(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_234_91")
}

/// ```typescript
/// scanRepository(root: string, detectors: readonly Detector[] = [], options: ScanOptions = {}): Promise<ScanResult>
/// ```
pub fn scan_repository(
    _root_1: &str,
    _detectors_2: Option<&[serde_json::Value]>,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanRepository")
}

/// ```typescript
/// scanProjects(paths: readonly string[], detectors: readonly Detector[] = [], options: ScanOptions = {}): Promise<MultiScanResult>
/// ```
pub fn scan_projects(
    _paths_1: &[String],
    _detectors_2: Option<&[serde_json::Value]>,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::MultiScanResult> {
    crate::stub(SOURCE, "scanProjects")
}

/// ```typescript
/// callback_273_40(path)
/// ```
pub fn scan_projects_callback_273_40(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_40")
}

/// ```typescript
/// callback_273_72(left, right)
/// ```
pub fn scan_projects_callback_273_72(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_72")
}

/// ```typescript
/// callback_282_67(sum, project)
/// ```
pub fn scan_projects_callback_282_67(
    _sum_1: &serde_json::Value,
    _project_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_282_67")
}
