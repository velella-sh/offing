//! Scaffold for `src/rule-resources.ts`.

const SOURCE: &str = "src/rule-resources.ts";

/// ```typescript
/// ruleUri(id: string): string
/// ```
pub fn rule_uri(_id_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ruleUri")
}

/// ```typescript
/// toRuleDocument(rule: RegistryV2Rule): RuleDocument
/// ```
pub fn to_rule_document(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toRuleDocument")
}
