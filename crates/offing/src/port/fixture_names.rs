//! Scaffold for `src/fixture-names.ts`.

const SOURCE: &str = "src/fixture-names.ts";

/// ```typescript
/// scannerRecognizesFixtureName(name: string): boolean
/// ```
pub fn scanner_recognizes_fixture_name(_name_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "scannerRecognizesFixtureName")
}

/// ```typescript
/// fixtureRealName(storedName: string): string
/// ```
pub fn fixture_real_name(_stored_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fixtureRealName")
}

/// ```typescript
/// restoreFixtureNames(directory: string): Promise<void>
/// ```
pub fn restore_fixture_names(_directory_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "restoreFixtureNames")
}
