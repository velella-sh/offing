//! Scaffold for `src/detectors/more-languages/parse.ts`.

const SOURCE: &str = "src/detectors/more-languages/parse.ts";

/// ```typescript
/// lines(contents: string): string[]
/// ```
pub fn lines(_contents_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "lines")
}

/// ```typescript
/// callback_8_38(line)
/// ```
pub fn lines_callback_8_38(_line_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_8_38")
}

/// ```typescript
/// parseRockspec(contents: string): Declaration[]
/// ```
pub fn parse_rockspec(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseRockspec")
}

/// ```typescript
/// perlClause(clause: string): string
/// ```
pub fn perl_clause(_clause_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "perlClause")
}

/// ```typescript
/// parseCpanfile(contents: string): Declaration[]
/// ```
pub fn parse_cpanfile(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCpanfile")
}

/// ```typescript
/// parseStackYaml(contents: string): Declaration[]
/// ```
pub fn parse_stack_yaml(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseStackYaml")
}

/// ```typescript
/// callback_50_40(line, index)
/// ```
pub fn parse_stack_yaml_callback_50_40(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_40")
}

/// ```typescript
/// callback_55_25(item)
/// ```
pub fn parse_stack_yaml_callback_55_25(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_25")
}

/// ```typescript
/// parseCabal(contents: string): Declaration[]
/// ```
pub fn parse_cabal(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCabal")
}

/// ```typescript
/// callback_62_31(line)
/// ```
pub fn parse_cabal_callback_62_31(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_31")
}

/// ```typescript
/// indent(line: string): number
/// ```
pub fn parse_cabal_indent(_line_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "indent")
}

/// ```typescript
/// callback_72_10(entry)
/// ```
pub fn parse_cabal_callback_72_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_10")
}

/// ```typescript
/// callback_73_13(value)
/// ```
pub fn parse_cabal_callback_73_13(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_13")
}

/// ```typescript
/// callback_74_10(value)
/// ```
pub fn parse_cabal_callback_74_10(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_10")
}

/// ```typescript
/// callback_76_48(_match, set: string)
/// ```
pub fn parse_cabal_callback_74_10_callback_76_48(
    _ts_match_1: &serde_json::Value,
    _set_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_48")
}

/// ```typescript
/// callback_79_18(item)
/// ```
pub fn parse_cabal_callback_74_10_callback_76_48_callback_79_18(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_18")
}

/// ```typescript
/// juliaClause(clause: string): string
/// ```
pub fn julia_clause(_clause_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "juliaClause")
}

/// ```typescript
/// parseJuliaProject(contents: string): Declaration[]
/// ```
pub fn parse_julia_project(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseJuliaProject")
}

/// ```typescript
/// parseJuliaManifest(contents: string): Declaration[]
/// ```
pub fn parse_julia_manifest(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseJuliaManifest")
}
