//! Scaffold for `src/scan-builtins.ts`.

const SOURCE: &str = "src/scan-builtins.ts";

/// ```typescript
/// scanWithBuiltIns(root: string, options?: ScanOptions): Promise<ScanResult>
/// ```
pub fn scan_with_built_ins(
    _root_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanWithBuiltIns")
}

/// ```typescript
/// scanWithActionTree(root: string, source: ActionTreeSource): Promise<ScanResult>
/// ```
pub fn scan_with_action_tree(
    _root_1: &str,
    _source_2: &serde_json::Value,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanWithActionTree")
}

/// ```typescript
/// callback_18_42(detector)
/// ```
pub fn scan_with_action_tree_callback_18_42(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_42")
}

/// ```typescript
/// diffWithBuiltIns(root: string, range: string): Promise<DiffResult>
/// ```
pub fn diff_with_built_ins(_root_1: &str, _range_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diffWithBuiltIns")
}

/// ```typescript
/// scanRefWithBuiltIns(root: string, ref: string): Promise<Finding[]>
/// ```
pub fn scan_ref_with_built_ins(
    _root_1: &str,
    _ts_ref_2: &str,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "scanRefWithBuiltIns")
}

/// ```typescript
/// builtInScanSignatures(dataVersion: string): Record<string, string>
/// ```
pub fn built_in_scan_signatures(_data_version_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "builtInScanSignatures")
}

/// ```typescript
/// cachedBuiltInFindings(root: string, cache: ScanCache, scannedAt: string, dataVersion: string)
/// ```
pub fn cached_built_in_findings(
    _root_1: &str,
    _cache_2: &serde_json::Value,
    _scanned_at_3: &str,
    _data_version_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cachedBuiltInFindings")
}
