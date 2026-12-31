//! Scaffold for `src/package-files.ts`.

const SOURCE: &str = "src/package-files.ts";

/// ```typescript
/// findPackageFile(path: string, moduleUrl: string): Promise<string>
/// ```
pub fn find_package_file(_path_1: &str, _module_url_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "findPackageFile")
}

/// ```typescript
/// findPackageFileSync(path: string, moduleUrl: string): string
/// ```
pub fn find_package_file_sync(_path_1: &str, _module_url_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "findPackageFileSync")
}

/// ```typescript
/// readBoundedFile(path: string): Promise<BoundedReadResult | undefined>
/// ```
pub fn read_bounded_file(_path_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readBoundedFile")
}

/// ```typescript
/// jsonNestingDepth(contents: string): number
/// ```
pub fn json_nesting_depth(_contents_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "jsonNestingDepth")
}

/// ```typescript
/// parseBoundedJson(contents: string): BoundedParseResult | undefined
/// ```
pub fn parse_bounded_json(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseBoundedJson")
}
