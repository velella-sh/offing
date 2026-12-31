//! Scaffold for `src/snippet-symbols.ts`.

const SOURCE: &str = "src/snippet-symbols.ts";

/// ```typescript
/// usageRules(registry: Registry): Promise<RegistryV2Rule[]>
/// ```
pub fn usage_rules(_registry_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "usageRules")
}

/// ```typescript
/// callback_47_5(rule)
/// ```
pub fn usage_rules_callback_47_5(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_5")
}

/// ```typescript
/// symbolFinding(rule: RegistryV2Rule, location: SourceLocation, registry: Registry): Finding
/// ```
pub fn symbol_finding(
    _rule_1: &serde_json::Value,
    _location_2: &crate::types::SourceLocation,
    _registry_3: &serde_json::Value,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "symbolFinding")
}

/// ```typescript
/// guardFindings(path: string, content: string, language: SourceLanguage, registry: RuntimeRegistry, rules: readonly RegistryV2Rule[], project?: SnippetProjectFile): Promise<Finding[]>
/// ```
pub fn guard_findings(
    _path_1: &str,
    _content_2: &str,
    _language_3: &crate::types::SourceLanguage,
    _registry_4: &serde_json::Value,
    _rules_5: &[serde_json::Value],
    _project_6: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "guardFindings")
}

/// ```typescript
/// callback_90_36({ module })
/// ```
pub fn guard_findings_callback_90_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_36")
}

/// ```typescript
/// callback_92_42({ candidates })
/// ```
pub fn guard_findings_callback_92_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_42")
}

/// ```typescript
/// callback_93_38(target)
/// ```
pub fn guard_findings_callback_92_42_callback_93_38(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_38")
}

/// ```typescript
/// withoutSuperseded(findings: Finding[]): Finding[]
/// ```
pub fn without_superseded(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "withoutSuperseded")
}

/// ```typescript
/// callback_107_36(finding)
/// ```
pub fn without_superseded_callback_107_36(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_36")
}

/// ```typescript
/// callback_109_5({ ruleId, location })
/// ```
pub fn without_superseded_callback_109_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_5")
}

/// ```typescript
/// snippetSymbolFindings(path: string, content: string, event?: "removed", project?: SnippetProjectFile): Promise<Finding[]>
/// ```
pub fn snippet_symbol_findings(
    _path_1: &str,
    _content_2: &str,
    _event_3: Option<&str>,
    _project_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "snippetSymbolFindings")
}

/// ```typescript
/// callback_123_43(rule)
/// ```
pub fn snippet_symbol_findings_callback_123_43(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_43")
}

/// ```typescript
/// callback_129_15(rule)
/// ```
pub fn snippet_symbol_findings_callback_129_15(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_15")
}

/// ```typescript
/// callback_132_19(rule)
/// ```
pub fn snippet_symbol_findings_callback_132_19(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_19")
}

/// ```typescript
/// callback_133_41({ location })
/// ```
pub fn snippet_symbol_findings_callback_132_19_callback_133_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_41")
}
