//! Scaffold for `src/detectors/ci-images/parse-jenkinsfile.ts`.

const SOURCE: &str = "src/detectors/ci-images/parse-jenkinsfile.ts";

/// ```typescript
/// tokenize(contents: string): Token[]
/// ```
pub fn tokenize(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "tokenize")
}

/// ```typescript
/// literal(tokens: readonly Token[], index: number): CiReference | undefined
/// ```
pub fn literal(
    _tokens_1: &[serde_json::Value],
    _index_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "literal")
}

/// ```typescript
/// blockImages(tokens: readonly Token[], open: number): CiReference[]
/// ```
pub fn block_images(
    _tokens_1: &[serde_json::Value],
    _open_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "blockImages")
}

/// ```typescript
/// dockerImages(tokens: readonly Token[], index: number): CiReference[]
/// ```
pub fn docker_images(
    _tokens_1: &[serde_json::Value],
    _index_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dockerImages")
}

/// ```typescript
/// parseJenkinsfile(contents: string): CiParseResult
/// ```
pub fn parse_jenkinsfile(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseJenkinsfile")
}

/// ```typescript
/// callback_64_20(token, index)
/// ```
pub fn parse_jenkinsfile_callback_64_20(
    _token_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_20")
}
