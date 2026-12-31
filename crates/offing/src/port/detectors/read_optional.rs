//! Scaffold for `src/detectors/read-optional.ts`.

const SOURCE: &str = "src/detectors/read-optional.ts";

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}
