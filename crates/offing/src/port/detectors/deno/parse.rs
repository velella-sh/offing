//! Scaffold for `src/detectors/deno/parse.ts`.

const SOURCE: &str = "src/detectors/deno/parse.ts";

/// ```typescript
/// exactVersionPin(text: string): string | undefined
/// ```
pub fn exact_version_pin(_text_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "exactVersionPin")
}

/// ```typescript
/// stripLineComment(line: string): string
/// ```
pub fn strip_line_comment(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stripLineComment")
}

/// ```typescript
/// parseBunVersion(contents: string): DenoDeclaration[]
/// ```
pub fn parse_bun_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseBunVersion")
}

/// ```typescript
/// parseBunfig(contents: string): DenoDeclaration[]
/// ```
pub fn parse_bunfig(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseBunfig")
}

/// ```typescript
/// parseDenoJson(contents: string): DenoDeclaration[]
/// ```
pub fn parse_deno_json(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseDenoJson")
}

/// ```typescript
/// checkMember(parent: typeof root, key: string, kind: "deno-runtime" | "bun-runtime")
/// ```
pub fn parse_deno_json_check_member(
    _parent_1: &serde_json::Value,
    _key_2: &str,
    _kind_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkMember")
}
