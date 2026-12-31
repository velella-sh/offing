//! Scaffold for `src/rule-test.ts`.

const SOURCE: &str = "src/rule-test.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn rule_test_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// ruleRegistryDirectory(root: string): Promise<{ directory: string; label: string }>
/// ```
pub fn rule_registry_directory(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ruleRegistryDirectory")
}

/// ```typescript
/// findRule(root: string, ruleId: string): Promise<FoundRule>
/// ```
pub fn find_rule(_root_1: &str, _rule_id_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findRule")
}

/// ```typescript
/// callback_95_7(candidate)
/// ```
pub fn find_rule_callback_95_7(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_7")
}

/// ```typescript
/// callback_101_11(left, right)
/// ```
pub fn find_rule_callback_101_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_11")
}

/// ```typescript
/// usageObservations(directory: string, ruleId: string, rule: Record<string, unknown>): Promise<FixtureObservation[]>
/// ```
pub fn usage_observations(
    _directory_1: &str,
    _rule_id_2: &str,
    _rule_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "usageObservations")
}

/// ```typescript
/// callback_132_39(usage: SourceUsage)
/// ```
pub fn usage_observations_callback_132_39(
    _usage_1: &crate::types::SourceUsage,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_39")
}

/// ```typescript
/// findingObservations(findings: readonly Finding[]): FixtureObservation[]
/// ```
pub fn finding_observations(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "findingObservations")
}

/// ```typescript
/// callback_140_23(finding)
/// ```
pub fn finding_observations_callback_140_23(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_23")
}

/// ```typescript
/// exportFiles(directory: string, depth = 0): Promise<string[]>
/// ```
pub fn export_files(
    _directory_1: &str,
    _depth_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "exportFiles")
}

/// ```typescript
/// callback_157_36(left, right)
/// ```
pub fn export_files_callback_157_36(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_36")
}

/// ```typescript
/// inventoryObservations(directory: string, ruleId: string): Promise<FixtureObservation[]>
/// ```
pub fn inventory_observations(
    _directory_1: &str,
    _rule_id_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "inventoryObservations")
}

/// ```typescript
/// callback_172_13(result)
/// ```
pub fn inventory_observations_callback_172_13(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_13")
}

/// ```typescript
/// callback_172_52(finding)
/// ```
pub fn inventory_observations_callback_172_13_callback_172_52(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_52")
}

/// ```typescript
/// callback_173_10(result)
/// ```
pub fn inventory_observations_callback_173_10(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_10")
}

/// ```typescript
/// observeFixture(fixture: string, ruleId: string, rule: Record<string, unknown>): Promise<{ findings: FixtureObservation[]; usages: FixtureObservation[] }>
/// ```
pub fn observe_fixture(
    _fixture_1: &str,
    _rule_id_2: &str,
    _rule_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "observeFixture")
}

/// ```typescript
/// callback_192_51(finding)
/// ```
pub fn observe_fixture_callback_192_51(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_51")
}

/// ```typescript
/// isDirectory(path: string): Promise<boolean>
/// ```
pub fn is_directory(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDirectory")
}

/// ```typescript
/// describe(observations: readonly FixtureObservation[]): string[]
/// ```
pub fn describe(_observations_1: &[serde_json::Value]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "describe")
}

/// ```typescript
/// callback_211_27(observation)
/// ```
pub fn describe_callback_211_27(
    _observation_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_211_27")
}

/// ```typescript
/// fixtureOutcome(kind: "match" | "clean", directory: string, ruleId: string, findings: FixtureOutcome["findings"], usages: FixtureOutcome["usages"]): FixtureOutcome
/// ```
pub fn fixture_outcome(
    _kind_1: &str,
    _directory_2: &str,
    _rule_id_3: &str,
    _findings_4: &serde_json::Value,
    _usages_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fixtureOutcome")
}

/// ```typescript
/// testRule(ruleId: string, options: RuleTestOptions = {}): Promise<RuleTestResult>
/// ```
pub fn test_rule(
    _rule_id_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "testRule")
}

/// ```typescript
/// shownPath(path: string): string
/// ```
pub fn test_rule_shown_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "shownPath")
}

/// ```typescript
/// callback_267_28(fixture)
/// ```
pub fn test_rule_callback_267_28(
    _fixture_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_267_28")
}

/// ```typescript
/// renderRuleTestText(result: RuleTestResult): string
/// ```
pub fn render_rule_test_text(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRuleTestText")
}
