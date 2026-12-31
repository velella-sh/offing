//! Scaffold for `src/fix/kit/guarded.ts`.

const SOURCE: &str = "src/fix/kit/guarded.ts";

/// ```typescript
/// permissionFlag(flags: ReadonlySet<string>): string
/// ```
pub fn permission_flag(_flags_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "permissionFlag")
}

/// ```typescript
/// guardedPlan(root: string, target: PlannerTarget): Promise<FixPlan>
/// ```
pub fn guarded_plan(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "guardedPlan")
}

/// ```typescript
/// callback_46_38()
/// ```
pub fn guarded_plan_callback_46_38() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_38")
}

/// ```typescript
/// callback_52_28({ line, ...refusal })
/// ```
pub fn guarded_plan_callback_52_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_28")
}
