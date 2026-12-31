//! Scaffold for `src/detectors/python/project.ts`.

const SOURCE: &str = "src/detectors/python/project.ts";

/// ```typescript
/// collectDeclarations(root: string, projectRoot: string, unclassified: DetectorUnclassifiedReference[]): Promise<Declaration[]>
/// ```
pub fn collect_declarations(
    _root_1: &str,
    _project_root_2: &str,
    _unclassified_3: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectDeclarations")
}

/// ```typescript
/// scanProject(root: string, directory: string, unclassified: DetectorUnclassifiedReference[]): Promise<ProjectScan | undefined>
/// ```
pub fn scan_project(
    _root_1: &str,
    _directory_2: &str,
    _unclassified_3: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scanProject")
}

/// ```typescript
/// shareRootLockfile(root: string, projects: ProjectScan[]): Promise<void>
/// ```
pub fn share_root_lockfile(
    _root_1: &str,
    _projects_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "shareRootLockfile")
}
