//! Scaffold for `src/ci-gate/refs.ts`.

const SOURCE: &str = "src/ci-gate/refs.ts";

/// ```typescript
/// validSha(sha: string): boolean
/// ```
pub fn valid_sha(_sha_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validSha")
}

/// ```typescript
/// commitExists(root: string, sha: string): boolean
/// ```
pub fn commit_exists(_root_1: &str, _sha_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "commitExists")
}

/// ```typescript
/// obtainCommit(root: string, sha: string, depth: number | undefined): boolean
/// ```
pub fn obtain_commit(
    _root_1: &str,
    _sha_2: &str,
    _depth_3: Option<f64>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "obtainCommit")
}

/// ```typescript
/// pushState(root: string, event: EventRefs, base: string, head: string): boolean | null
/// ```
pub fn push_state(
    _root_1: &str,
    _event_2: &serde_json::Value,
    _base_3: &str,
    _head_4: &str,
) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "pushState")
}

/// ```typescript
/// conflict(explicit: string | undefined, provided: string | undefined): boolean
/// ```
pub fn conflict(_explicit_1: Option<&str>, _provided_2: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "conflict")
}

/// ```typescript
/// invalidOptions(event: EventRefs, options: RefOptions): string | undefined
/// ```
pub fn invalid_options(
    _event_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "invalidOptions")
}

/// ```typescript
/// callback_78_25(value)
/// ```
pub fn invalid_options_callback_78_25(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_25")
}

/// ```typescript
/// headRef(root: string, event: EventRefs, options: RefOptions): string
/// ```
pub fn head_ref(
    _root_1: &str,
    _event_2: &serde_json::Value,
    _options_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "headRef")
}

/// ```typescript
/// resolveCiRange(root: string, event: EventRefs, options: RefOptions): Range
/// ```
pub fn resolve_ci_range(
    _root_1: &str,
    _event_2: &serde_json::Value,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveCiRange")
}
