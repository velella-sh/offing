//! Scaffold for `src/conformance/checks/determinism.ts`.

const SOURCE: &str = "src/conformance/checks/determinism.ts";

/// ```typescript
/// run({ detector, fixture })
/// ```
pub fn run(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}
