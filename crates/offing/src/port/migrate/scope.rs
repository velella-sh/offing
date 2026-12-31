//! Scaffold for `src/migrate/scope.ts`.

const SOURCE: &str = "src/migrate/scope.ts";

/// ```typescript
/// normalizePath(path: string): string
/// ```
pub fn normalize_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizePath")
}

/// ```typescript
/// comparePaths(left: string, right: string): number
/// ```
pub fn compare_paths(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "comparePaths")
}

/// ```typescript
/// companionLockfiles(manifestPath: string): string[]
/// ```
pub fn companion_lockfiles(_manifest_path_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "companionLockfiles")
}

/// ```typescript
/// callback_26_25(name)
/// ```
pub fn companion_lockfiles_callback_26_25(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_25")
}

/// ```typescript
/// allowedChangePaths(input: {
///   findingPath: string;
///   checkPaths?: readonly string[];
///   relatedPaths?: readonly string[];
/// }): string[]
/// ```
pub fn allowed_change_paths(_input_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "allowedChangePaths")
}
