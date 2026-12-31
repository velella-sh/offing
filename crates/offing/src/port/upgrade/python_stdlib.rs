//! Scaffold for `src/upgrade/python-stdlib.ts`.

const SOURCE: &str = "src/upgrade/python-stdlib.ts";

/// ```typescript
/// levelFor(rule: RegistryV2Rule): UpgradeIssue["level"] | undefined
/// ```
pub fn level_for(_rule_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "levelFor")
}

/// ```typescript
/// appliesToTarget(rule: RegistryV2Rule, target: UpgradeTarget): boolean
/// ```
pub fn applies_to_target(
    _rule_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "appliesToTarget")
}

/// ```typescript
/// applies(root)
/// ```
pub fn applies(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root, target)
/// ```
pub fn analyze(
    _root_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_41_7(rule)
/// ```
pub fn analyze_callback_41_7(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_7")
}

/// ```typescript
/// callback_43_33(matcher)
/// ```
pub fn analyze_callback_41_7_callback_43_33(
    _matcher_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_33")
}

/// ```typescript
/// callback_51_24(rule)
/// ```
pub fn analyze_callback_51_24(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_24")
}

/// ```typescript
/// callback_53_41(rule)
/// ```
pub fn analyze_callback_53_41(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_41")
}
