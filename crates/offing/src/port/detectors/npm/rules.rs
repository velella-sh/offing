//! Scaffold for `src/detectors/npm/rules.ts`.

const SOURCE: &str = "src/detectors/npm/rules.ts";

/// ```typescript
/// loadPackageRules(): Promise<readonly PackageRule[]>
/// ```
pub fn load_package_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "loadPackageRules")
}

/// ```typescript
/// callback_34_13(rule)
/// ```
pub fn load_package_rules_callback_34_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_13")
}

/// ```typescript
/// callback_34_72({ kind })
/// ```
pub fn load_package_rules_callback_34_13_callback_34_72(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_72")
}

/// ```typescript
/// callback_35_14(rule)
/// ```
pub fn load_package_rules_callback_35_14(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_14")
}

/// ```typescript
/// loadNodeRules(): Promise<readonly NodeRule[]>
/// ```
pub fn load_node_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "loadNodeRules")
}

/// ```typescript
/// callback_43_43(rule)
/// ```
pub fn load_node_rules_callback_43_43(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_43")
}

/// ```typescript
/// declaredDependencyAffected(project: NpmProject, rule: PackageRule, range: string): boolean
/// ```
pub fn declared_dependency_affected(
    _project_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _range_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "declaredDependencyAffected")
}

/// ```typescript
/// callback_56_75(version)
/// ```
pub fn declared_dependency_affected_callback_56_75(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_75")
}

/// ```typescript
/// callback_60_21(version)
/// ```
pub fn declared_dependency_affected_callback_60_21(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_21")
}

/// ```typescript
/// transitiveMatch(project: NpmProject, rule: PackageRule, declared: Map<string, { range: string; section: string }>): MatchedPackageRule | undefined
/// ```
pub fn transitive_match(
    _project_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
    _declared_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "transitiveMatch")
}

/// ```typescript
/// callback_74_64(version)
/// ```
pub fn transitive_match_callback_74_64(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_64")
}

/// ```typescript
/// matchPackageRules(project: NpmProject, packageRules: readonly PackageRule[]): MatchedPackageRule[]
/// ```
pub fn match_package_rules(
    _project_1: &serde_json::Value,
    _package_rules_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matchPackageRules")
}

/// ```typescript
/// mentionKey(directory: string, name: string): string
/// ```
pub fn mention_key(_directory_1: &str, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "mentionKey")
}

/// ```typescript
/// unmeasuredMentions(root: string, matched: readonly MatchedPackageRule[], usagesByRule: ReadonlyMap<string, SourceUsage[]>, projectDirectories: string[]): Promise<Set<string>>
/// ```
pub fn unmeasured_mentions(
    _root_1: &str,
    _matched_2: &[serde_json::Value],
    _usages_by_rule_3: &serde_json::Value,
    _project_directories_4: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unmeasuredMentions")
}

/// ```typescript
/// callback_114_33({ rule, project })
/// ```
pub fn unmeasured_mentions_callback_114_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_114_33")
}

/// ```typescript
/// callback_118_67({ rule })
/// ```
pub fn unmeasured_mentions_callback_118_67(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_67")
}

/// ```typescript
/// callback_121_15({ rule, project })
/// ```
pub fn unmeasured_mentions_callback_121_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_15")
}

/// ```typescript
/// callback_124_22({ location })
/// ```
pub fn unmeasured_mentions_callback_121_15_callback_124_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_22")
}

/// ```typescript
/// callback_128_12({ rule, project })
/// ```
pub fn unmeasured_mentions_callback_128_12(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_12")
}

/// ```typescript
/// matchedRuleFinding(root: string, { rule, project, range, section, via }: MatchedPackageRule, usagesByRule: Map<string, SourceUsage[]>, projectDirectories: string[], mentioned: ReadonlySet<string>): DetectorFinding
/// ```
pub fn matched_rule_finding(
    _root_1: &str,
    _binding_2: &serde_json::Value,
    _usages_by_rule_3: &serde_json::Value,
    _project_directories_4: &[String],
    _mentioned_5: &serde_json::Value,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "matchedRuleFinding")
}
