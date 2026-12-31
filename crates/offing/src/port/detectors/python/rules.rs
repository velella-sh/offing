//! Scaffold for `src/detectors/python/rules.ts`.

const SOURCE: &str = "src/detectors/python/rules.ts";

/// ```typescript
/// loadRules(): Promise<readonly PythonRule[]>
/// ```
pub fn load_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "loadRules")
}

/// ```typescript
/// callback_10_13(rule)
/// ```
pub fn load_rules_callback_10_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_13")
}

/// ```typescript
/// callback_10_72({ kind })
/// ```
pub fn load_rules_callback_10_13_callback_10_72(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_72")
}

/// ```typescript
/// callback_11_26(rule)
/// ```
pub fn load_rules_callback_11_26(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_11_26")
}
