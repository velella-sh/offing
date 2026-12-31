//! Scaffold for `src/paths.ts`.

const SOURCE: &str = "src/paths.ts";

/// ```typescript
/// toPosixPath(path: string, separator: string = sep): string
/// ```
pub fn to_posix_path(_path_1: &str, _separator_2: Option<&str>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "toPosixPath")
}

/// ```typescript
/// childPosixPath(prefix: string, name: string): string
/// ```
pub fn child_posix_path(_prefix_1: &str, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "childPosixPath")
}

/// ```typescript
/// relativePosix(root: string, target: string): string
/// ```
pub fn relative_posix(_root_1: &str, _target_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "relativePosix")
}
