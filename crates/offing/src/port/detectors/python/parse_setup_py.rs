//! Scaffold for `src/detectors/python/parse-setup-py.ts`.

const SOURCE: &str = "src/detectors/python/parse-setup-py.ts";

/// ```typescript
/// collectSetupRuntime(path: string, contents: string): Promise<Declaration[]>
/// ```
pub fn collect_setup_runtime(
    _path_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectSetupRuntime")
}
