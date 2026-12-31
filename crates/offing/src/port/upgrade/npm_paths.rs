//! Scaffold for `src/upgrade/npm-paths.ts`.

const SOURCE: &str = "src/upgrade/npm-paths.ts";

/// ```typescript
/// packageRecords(text: string): RecordValue
/// ```
pub fn package_records(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "packageRecords")
}

/// ```typescript
/// installedPath(packages: RecordValue, parent: string, name: string): string | undefined
/// ```
pub fn installed_path(
    _packages_1: &serde_json::Value,
    _parent_2: &str,
    _name_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "installedPath")
}

/// ```typescript
/// installedDependencies(packages: RecordValue, parent: string, names: string[]): Set<string>
/// ```
pub fn installed_dependencies(
    _packages_1: &serde_json::Value,
    _parent_2: &str,
    _names_3: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "installedDependencies")
}

/// ```typescript
/// callback_32_27(name)
/// ```
pub fn installed_dependencies_callback_32_27(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_27")
}

/// ```typescript
/// callback_33_31(path)
/// ```
pub fn installed_dependencies_callback_33_31(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_31")
}

/// ```typescript
/// npmPaths(text: string): (path: string) => string[] | undefined
/// ```
pub fn npm_paths(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "npmPaths")
}

/// ```typescript
/// callback_50_10(path)
/// ```
pub fn npm_paths_callback_50_10(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_10")
}
