//! Scaffold for `src/ci-gate/github.ts`.

const SOURCE: &str = "src/ci-gate/github.ts";

/// ```typescript
/// property(value: unknown, key: string): unknown
/// ```
pub fn property(
    _value_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "property")
}

/// ```typescript
/// sha(value: unknown, key: string): string | undefined
/// ```
pub fn sha(_value_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "sha")
}

/// ```typescript
/// githubRefs(name: string | undefined, payload: unknown): EventRefs
/// ```
pub fn github_refs(
    _name_1: Option<&str>,
    _payload_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubRefs")
}
