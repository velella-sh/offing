//! Scaffold for `src/fix/kit/define.ts`.

const SOURCE: &str = "src/fix/kit/define.ts";

/// ```typescript
/// matches(finding: Finding, rule: Rule): boolean
/// ```
pub fn matches(
    _finding_1: &crate::types::Finding,
    _rule_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// defineCodemod(definition: Definition): Fixer
/// ```
pub fn define_codemod(_definition_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "defineCodemod")
}

/// ```typescript
/// callback_24_41(rule)
/// ```
pub fn define_codemod_callback_24_41(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_41")
}

/// ```typescript
/// covers(finding)
/// ```
pub fn define_codemod_covers(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "covers")
}

/// ```typescript
/// callback_28_81(rule)
/// ```
pub fn define_codemod_covers_callback_28_81(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_81")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn define_codemod_plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_30_47(finding)
/// ```
pub fn define_codemod_plan_callback_30_47(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_47")
}

/// ```typescript
/// callback_31_36(candidate)
/// ```
pub fn define_codemod_plan_callback_30_47_callback_31_36(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_36")
}
