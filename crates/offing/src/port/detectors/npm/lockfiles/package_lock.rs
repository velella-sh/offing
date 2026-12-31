//! Scaffold for `src/detectors/npm/lockfiles/package-lock.ts`.

const SOURCE: &str = "src/detectors/npm/lockfiles/package-lock.ts";

/// ```typescript
/// packageNameFromNodeModulesPath(path: string): string | undefined
/// ```
pub fn package_name_from_node_modules_path(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "packageNameFromNodeModulesPath")
}

/// ```typescript
/// parsePackageLock(contents: string, { versions: target, graph }: LockData): void
/// ```
pub fn parse_package_lock(
    _contents_1: &str,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parsePackageLock")
}

/// ```typescript
/// visit(dependencies: Record<string, unknown> | undefined): void
/// ```
pub fn parse_package_lock_visit(
    _dependencies_1: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}
