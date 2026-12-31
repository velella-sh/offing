//! Scaffold for `src/detectors/python/parse-version-files.ts`.

const SOURCE: &str = "src/detectors/python/parse-version-files.ts";

/// ```typescript
/// callback_17_5({ value, line }: { value: string; line: number })
/// ```
pub fn callback_17_5(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_5")
}

/// ```typescript
/// collectVersionFiles(root: string, projectRoot: string, unclassified: DetectorUnclassifiedReference[]): Promise<Declaration[]>
/// ```
pub fn collect_version_files(
    _root_1: &str,
    _project_root_2: &str,
    _unclassified_3: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectVersionFiles")
}

/// ```typescript
/// collectCondaEnvironment(root: string, projectRoot: string, dependencies: Map<string, DirectDependency>, resolved: ResolvedVersions, unclassified: DetectorUnclassifiedReference[]): Promise<Declaration[]>
/// ```
pub fn collect_conda_environment(
    _root_1: &str,
    _project_root_2: &str,
    _dependencies_3: &serde_json::Value,
    _resolved_4: &serde_json::Value,
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectCondaEnvironment")
}
