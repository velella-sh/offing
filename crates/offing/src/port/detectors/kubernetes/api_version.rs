//! Scaffold for `src/detectors/kubernetes/api-version.ts`.

const SOURCE: &str = "src/detectors/kubernetes/api-version.ts";

/// ```typescript
/// splitApiVersion(value: string): ApiVersion | undefined
/// ```
pub fn split_api_version(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "splitApiVersion")
}

/// ```typescript
/// isKind(value: string): boolean
/// ```
pub fn is_kind(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isKind")
}

/// ```typescript
/// ruleVersion(version: string): string | undefined
/// ```
pub fn rule_version(_version_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "ruleVersion")
}
