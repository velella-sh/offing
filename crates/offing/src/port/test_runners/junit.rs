//! Scaffold for `src/test-runners/junit.ts`.

const SOURCE: &str = "src/test-runners/junit.ts";

/// ```typescript
/// attribute(element: XmlElement, key: string): string | undefined
/// ```
pub fn attribute(
    _element_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "attribute")
}

/// ```typescript
/// identify(testCase: XmlElement): TestIdentity
/// ```
pub fn identify(_test_case_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "identify")
}

/// ```typescript
/// testKey(test: TestIdentity): string
/// ```
pub fn test_key(_test_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "testKey")
}

/// ```typescript
/// isCase(node: XmlElement): boolean
/// ```
pub fn is_case(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCase")
}

/// ```typescript
/// parseJUnit(contents: string, candidates: ReadonlySet<string>)
/// ```
pub fn parse_j_unit(
    _contents_1: &str,
    _candidates_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseJUnit")
}

/// ```typescript
/// callback_55_44(node)
/// ```
pub fn parse_j_unit_callback_55_44(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_44")
}

/// ```typescript
/// callback_63_39(node)
/// ```
pub fn parse_j_unit_callback_63_39(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_39")
}
