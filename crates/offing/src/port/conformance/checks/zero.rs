//! Scaffold for `src/conformance/checks/zero.ts`.

const SOURCE: &str = "src/conformance/checks/zero.ts";

/// ```typescript
/// run({ detector, fixture })
/// ```
pub fn run(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}
