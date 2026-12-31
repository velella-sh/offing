//! Scaffold for `src/detectors/python/parse-requirements.ts`.

const SOURCE: &str = "src/detectors/python/parse-requirements.ts";

/// ```typescript
/// requirementFiles(root: string): Promise<string[]>
/// ```
pub fn requirement_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "requirementFiles")
}

/// ```typescript
/// callback_11_15(entry)
/// ```
pub fn requirement_files_callback_11_15(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_11_15")
}

/// ```typescript
/// callback_12_12(entry)
/// ```
pub fn requirement_files_callback_12_12(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_12")
}

/// ```typescript
/// collectRequirementsFile(path: string, contents: string, target: Map<string, DirectDependency>, resolved: ResolvedVersions): void
/// ```
pub fn collect_requirements_file(
    _path_1: &str,
    _contents_2: &str,
    _target_3: &serde_json::Value,
    _resolved_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectRequirementsFile")
}
