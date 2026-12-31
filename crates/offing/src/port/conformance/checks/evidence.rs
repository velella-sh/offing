//! Scaffold for `src/conformance/checks/evidence.ts`.

const SOURCE: &str = "src/conformance/checks/evidence.ts";

/// ```typescript
/// run({ detector, fixture })
/// ```
pub fn run(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_10_9(source)
/// ```
pub fn run_callback_10_9(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_9")
}
