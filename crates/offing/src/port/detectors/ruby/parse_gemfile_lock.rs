//! Scaffold for `src/detectors/ruby/parse-gemfile-lock.ts`.

const SOURCE: &str = "src/detectors/ruby/parse-gemfile-lock.ts";

/// ```typescript
/// readSpec(state: LockState, rawLine: string, line: number): void
/// ```
pub fn read_spec(
    _state_1: &serde_json::Value,
    _raw_line_2: &str,
    _line_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readSpec")
}

/// ```typescript
/// readRubyVersion(state: LockState, rawLine: string, line: number): void
/// ```
pub fn read_ruby_version(
    _state_1: &serde_json::Value,
    _raw_line_2: &str,
    _line_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readRubyVersion")
}

/// ```typescript
/// parseGemfileLock(contents: string): GemfileLockDeclaration[]
/// ```
pub fn parse_gemfile_lock(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGemfileLock")
}
