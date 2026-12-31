//! Scaffold for `src/fix/kit/fixture.ts`.

const SOURCE: &str = "src/fix/kit/fixture.ts";

/// ```typescript
/// realName(name: string): string
/// ```
pub fn real_name(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "realName")
}

/// ```typescript
/// fixtureName(name: string): string
/// ```
pub fn fixture_name(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fixtureName")
}

/// ```typescript
/// fixtureFiles(directory: string, restoreNames: boolean): Promise<Map<string, Buffer>>
/// ```
pub fn fixture_files(
    _directory_1: &str,
    _restore_names_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fixtureFiles")
}

/// ```typescript
/// collect(directory: string, prefix: string, files: Map<string, Buffer>, restoreNames: boolean): Promise<void>
/// ```
pub fn collect(
    _directory_1: &str,
    _prefix_2: &str,
    _files_3: &serde_json::Value,
    _restore_names_4: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collect")
}

/// ```typescript
/// writeFixture(root: string, files: ReadonlyMap<string, Buffer>): Promise<void>
/// ```
pub fn write_fixture(_root_1: &str, _files_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeFixture")
}
