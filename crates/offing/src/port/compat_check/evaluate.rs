//! Scaffold for `src/compat-check/evaluate.ts`.

const SOURCE: &str = "src/compat-check/evaluate.ts";

/// ```typescript
/// domainOf(purl: string): IncompatibilityDomain
/// ```
pub fn domain_of(_purl_1: &str) -> crate::StubResult<crate::types::IncompatibilityDomain> {
    crate::stub(SOURCE, "domainOf")
}

/// ```typescript
/// rejection(subject: VersionFact, runtime: VersionFact)
/// ```
pub fn rejection(
    _subject_1: &serde_json::Value,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rejection")
}

/// ```typescript
/// evaluateFacts(facts: readonly VersionFact[]): Incompatibility[]
/// ```
pub fn evaluate_facts(
    _facts_1: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::Incompatibility>> {
    crate::stub(SOURCE, "evaluateFacts")
}

/// ```typescript
/// callback_50_41(requirement)
/// ```
pub fn evaluate_facts_callback_50_41(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_41")
}

/// ```typescript
/// key({ domain, subject, requires }: Incompatibility): string
/// ```
pub fn key(_binding_1: &crate::types::Incompatibility) -> crate::StubResult<String> {
    crate::stub(SOURCE, "key")
}

/// ```typescript
/// at({ purl, location }: Incompatibility["subject"])
/// ```
pub fn key_at(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "at")
}

/// ```typescript
/// findIncompatibilities(root: string, ignored: (path: string) => boolean = () => false): Promise<Incompatibility[]>
/// ```
pub fn find_incompatibilities(
    _root_1: &str,
    _ignored_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::Incompatibility>> {
    crate::stub(SOURCE, "findIncompatibilities")
}

/// ```typescript
/// callback_67_40()
/// ```
pub fn find_incompatibilities_callback_67_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_40")
}

/// ```typescript
/// callback_76_32(entry)
/// ```
pub fn find_incompatibilities_callback_76_32(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_32")
}

/// ```typescript
/// callback_76_80(left, right)
/// ```
pub fn find_incompatibilities_callback_76_80(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_80")
}
