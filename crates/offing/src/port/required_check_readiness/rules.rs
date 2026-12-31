//! Scaffold for `src/required-check-readiness/rules.ts`.

const SOURCE: &str = "src/required-check-readiness/rules.ts";

/// ```typescript
/// requiredChecks(input: unknown, branch: string): RulesEvidence
/// ```
pub fn required_checks(
    _input_1: &serde_json::Value,
    _branch_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requiredChecks")
}

/// ```typescript
/// callback_23_19(value): value is string
/// ```
pub fn required_checks_callback_23_19(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_23_19")
}
