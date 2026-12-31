//! Scaffold for `src/detectors/python/scripts.ts`.

const SOURCE: &str = "src/detectors/python/scripts.ts";

/// ```typescript
/// scanScripts(root: string, unclassified: DetectorUnclassifiedReference[]): Promise<ProjectScan[]>
/// ```
pub fn scan_scripts(
    _root_1: &str,
    _unclassified_2: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanScripts")
}

/// ```typescript
/// include(language)
/// ```
pub fn scan_scripts_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_17_70()
/// ```
pub fn scan_scripts_callback_17_70() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_70")
}

/// ```typescript
/// callback_33_23(left, right)
/// ```
pub fn scan_scripts_callback_33_23(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_23")
}
