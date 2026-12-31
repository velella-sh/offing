//! Scaffold for `src/upgrade/node-apis.ts`.

const SOURCE: &str = "src/upgrade/node-apis.ts";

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
/// symbolRules(): Promise<RegistryV2Rule[]>
/// ```
pub fn symbol_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "symbolRules")
}

/// ```typescript
/// callback_33_5(rule)
/// ```
pub fn symbol_rules_callback_33_5(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_5")
}

/// ```typescript
/// analyzeSymbols(root: string, rules: readonly RegistryV2Rule[]): Promise<SourceUsageAnalysis[]>
/// ```
pub fn analyze_symbols(
    _root_1: &str,
    _rules_2: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::SourceUsageAnalysis>> {
    crate::stub(SOURCE, "analyzeSymbols")
}

/// ```typescript
/// callback_39_34(rule)
/// ```
pub fn analyze_symbols_callback_39_34(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_34")
}

/// ```typescript
/// applies(root)
/// ```
pub fn applies(_root_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// callback_53_26(analysis)
/// ```
pub fn applies_callback_53_26(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_26")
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
/// callback_57_7(rule)
/// ```
pub fn analyze_callback_57_7(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_7")
}

/// ```typescript
/// callback_62_41(rule)
/// ```
pub fn analyze_callback_62_41(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_41")
}
