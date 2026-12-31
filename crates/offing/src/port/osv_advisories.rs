//! Scaffold for `src/osv-advisories.ts`.

const SOURCE: &str = "src/osv-advisories.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// advisoryIdsByRuleId(): Promise<Map<string, string[]>>
/// ```
pub fn advisory_ids_by_rule_id() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "advisoryIdsByRuleId")
}

/// ```typescript
/// callback_32_44(id): id is string
/// ```
pub fn advisory_ids_by_rule_id_callback_32_44(
    _id_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_32_44")
}

/// ```typescript
/// callback_33_7(left, right)
/// ```
pub fn advisory_ids_by_rule_id_callback_33_7(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_7")
}
