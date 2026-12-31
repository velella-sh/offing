//! Scaffold for `src/attestation/build.ts`.

const SOURCE: &str = "src/attestation/build.ts";

/// ```typescript
/// eventAtBuild(rule: RuleDetails, builtOn: string): LifecycleRule
/// ```
pub fn event_at_build(
    _rule_1: &serde_json::Value,
    _built_on_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "eventAtBuild")
}

/// ```typescript
/// callback_34_43({ url })
/// ```
pub fn event_at_build_callback_34_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_43")
}

/// ```typescript
/// sbomComponents(file: string, rules: readonly RegistryV2Rule[], builtOn: string): Promise<Observations>
/// ```
pub fn sbom_components(
    _file_1: &str,
    _rules_2: &[serde_json::Value],
    _built_on_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sbomComponents")
}

/// ```typescript
/// check({ purl, version })
/// ```
pub fn sbom_components_check(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// onMissingPurl(name, location)
/// ```
pub fn sbom_components_on_missing_purl(
    _name_1: &serde_json::Value,
    _location_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onMissingPurl")
}

/// ```typescript
/// callback_57_69(rule)
/// ```
pub fn sbom_components_callback_57_69(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_69")
}

/// ```typescript
/// unclassifiedIdentity(reference: UnclassifiedReference): ComponentIdentity
/// ```
pub fn unclassified_identity(
    _reference_1: &crate::types::UnclassifiedReference,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unclassifiedIdentity")
}

/// ```typescript
/// scanComponents(path: string, rules: readonly RegistryV2Rule[], builtOn: string): Promise<Observations>
/// ```
pub fn scan_components(
    _path_1: &str,
    _rules_2: &[serde_json::Value],
    _built_on_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanComponents")
}

/// ```typescript
/// callback_78_38(rule)
/// ```
pub fn scan_components_callback_78_38(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_38")
}

/// ```typescript
/// callback_86_31({ ruleId })
/// ```
pub fn scan_components_callback_86_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_31")
}

/// ```typescript
/// buildStatement(path: string, subject: string, sbom?: string): Promise<LifecycleStatement>
/// ```
pub fn build_statement(
    _path_1: &str,
    _subject_2: &str,
    _sbom_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildStatement")
}
