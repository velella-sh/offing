//! Scaffold for `src/detectors/go/parse-go-mod.ts`.

const SOURCE: &str = "src/detectors/go/parse-go-mod.ts";

/// ```typescript
/// requirement(line: string, lineNumber: number, comment: string): GoRequirementDeclaration | undefined
/// ```
pub fn requirement(
    _line_1: &str,
    _line_number_2: f64,
    _comment_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "requirement")
}

/// ```typescript
/// versionDirective(match: RegExpMatchArray, line: number): GoVersionDeclaration | GoToolchainDeclaration | undefined
/// ```
pub fn version_directive(
    _ts_match_1: &serde_json::Value,
    _line_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "versionDirective")
}

/// ```typescript
/// modLine(code: string, comment: string, line: number, state: ModState): GoModDeclaration | undefined
/// ```
pub fn mod_line(
    _code_1: &str,
    _comment_2: &str,
    _line_3: f64,
    _state_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "modLine")
}

/// ```typescript
/// parseGoMod(contents: string): GoModDeclaration[]
/// ```
pub fn parse_go_mod(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGoMod")
}
