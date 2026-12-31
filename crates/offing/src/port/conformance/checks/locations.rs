//! Scaffold for `src/conformance/checks/locations.ts`.

const SOURCE: &str = "src/conformance/checks/locations.ts";

/// ```typescript
/// isInsideRepository(root: string, target: string): boolean
/// ```
pub fn is_inside_repository(_root_1: &str, _target_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isInsideRepository")
}

/// ```typescript
/// run({ detector, fixture })
/// ```
pub fn run(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}
