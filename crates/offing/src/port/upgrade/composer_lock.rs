//! Scaffold for `src/upgrade/composer-lock.ts`.

const SOURCE: &str = "src/upgrade/composer-lock.ts";

/// ```typescript
/// parsePhpVersion(text: string): PhpVersion | undefined
/// ```
pub fn parse_php_version(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parsePhpVersion")
}

/// ```typescript
/// callback_51_64(part)
/// ```
pub fn parse_php_version_callback_51_64(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_64")
}

/// ```typescript
/// comparePhpVersions(left: PhpVersion, right: PhpVersion): number
/// ```
pub fn compare_php_versions(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "comparePhpVersions")
}

/// ```typescript
/// versionFromNumbers(parts: readonly number[]): PhpVersion
/// ```
pub fn version_from_numbers(_parts_1: &[f64]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "versionFromNumbers")
}

/// ```typescript
/// numericSegments(text: string): number
/// ```
pub fn numeric_segments(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "numericSegments")
}

/// ```typescript
/// inRange(lower: PhpVersion, upper: PhpVersion): Predicate
/// ```
pub fn in_range(
    _lower_1: &serde_json::Value,
    _upper_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inRange")
}

/// ```typescript
/// callback_88_10(version)
/// ```
pub fn in_range_callback_88_10(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_10")
}

/// ```typescript
/// caret(versionText: string): Predicate | undefined
/// ```
pub fn caret(_version_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "caret")
}

/// ```typescript
/// tilde(versionText: string): Predicate | undefined
/// ```
pub fn tilde(_version_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "tilde")
}

/// ```typescript
/// wildcard(versionText: string): Predicate | undefined
/// ```
pub fn wildcard(_version_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "wildcard")
}

/// ```typescript
/// callback_124_33(part)
/// ```
pub fn wildcard_callback_124_33(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_33")
}

/// ```typescript
/// callback_126_44(part)
/// ```
pub fn wildcard_callback_126_44(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_44")
}

/// ```typescript
/// callback_127_19(part)
/// ```
pub fn wildcard_callback_127_19(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_19")
}

/// ```typescript
/// callback_128_35()
/// ```
pub fn wildcard_callback_128_35() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_35")
}

/// ```typescript
/// hyphenRange(lowerText: string, upperText: string): Predicate | undefined
/// ```
pub fn hyphen_range(
    _lower_text_1: &str,
    _upper_text_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "hyphenRange")
}

/// ```typescript
/// callback_141_12(version)
/// ```
pub fn hyphen_range_callback_141_12(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_12")
}

/// ```typescript
/// appliesTo(text)
/// ```
pub fn applies_to(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// build()
/// ```
pub fn build() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "build")
}

/// ```typescript
/// callback_157_18()
/// ```
pub fn build_callback_157_18() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_18")
}

/// ```typescript
/// appliesTo(text)
/// ```
pub fn applies_to_2(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// build(text)
/// ```
pub fn build_2(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "build")
}

/// ```typescript
/// appliesTo(text)
/// ```
pub fn applies_to_3(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// build(text)
/// ```
pub fn build_3(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "build")
}

/// ```typescript
/// appliesTo(text)
/// ```
pub fn applies_to_4(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "appliesTo")
}

/// ```typescript
/// equalPredicate(target: PhpVersion): Predicate
/// ```
pub fn equal_predicate(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "equalPredicate")
}

/// ```typescript
/// callback_166_10(version)
/// ```
pub fn equal_predicate_callback_166_10(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_10")
}

/// ```typescript
/// ">"(target)
/// ```
pub fn unnamed(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\">\"")
}

/// ```typescript
/// callback_171_20(version)
/// ```
pub fn callback_171_20(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_20")
}

/// ```typescript
/// ">="(target)
/// ```
pub fn unnamed_2(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\">=\"")
}

/// ```typescript
/// callback_172_21(version)
/// ```
pub fn callback_172_21(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_21")
}

/// ```typescript
/// "<"(target)
/// ```
pub fn unnamed_3(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"<\"")
}

/// ```typescript
/// callback_173_20(version)
/// ```
pub fn callback_173_20(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_20")
}

/// ```typescript
/// "<="(target)
/// ```
pub fn unnamed_4(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"<=\"")
}

/// ```typescript
/// callback_174_21(version)
/// ```
pub fn callback_174_21(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_174_21")
}

/// ```typescript
/// "!="(target)
/// ```
pub fn unnamed_5(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"!=\"")
}

/// ```typescript
/// callback_175_21(version)
/// ```
pub fn callback_175_21(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_21")
}

/// ```typescript
/// "<>"(target)
/// ```
pub fn unnamed_6(_target_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "\"<>\"")
}

/// ```typescript
/// callback_176_21(version)
/// ```
pub fn callback_176_21(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_21")
}

/// ```typescript
/// parseTerm(term: string): Predicate | undefined
/// ```
pub fn parse_term(_term_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseTerm")
}

/// ```typescript
/// callback_190_39(rule)
/// ```
pub fn parse_term_callback_190_39(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_39")
}

/// ```typescript
/// parseAndGroup(group: string): Predicate | undefined
/// ```
pub fn parse_and_group(_group_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseAndGroup")
}

/// ```typescript
/// callback_201_51(term)
/// ```
pub fn parse_and_group_callback_201_51(
    _term_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_51")
}

/// ```typescript
/// callback_209_10(version)
/// ```
pub fn parse_and_group_callback_209_10(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_10")
}

/// ```typescript
/// callback_209_40(predicate)
/// ```
pub fn parse_and_group_callback_209_10_callback_209_40(
    _predicate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_40")
}

/// ```typescript
/// parseComposerConstraint(constraint: string): Predicate | undefined
/// ```
pub fn parse_composer_constraint(
    _constraint_1: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseComposerConstraint")
}

/// ```typescript
/// callback_221_10(version)
/// ```
pub fn parse_composer_constraint_callback_221_10(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_10")
}

/// ```typescript
/// callback_221_39(predicate)
/// ```
pub fn parse_composer_constraint_callback_221_10_callback_221_39(
    _predicate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_39")
}

/// ```typescript
/// matchesComposerConstraint(constraint: string, version: string): boolean | undefined
/// ```
pub fn matches_composer_constraint(
    _constraint_1: &str,
    _version_2: &str,
) -> crate::StubResult<Option<bool>> {
    crate::stub(SOURCE, "matchesComposerConstraint")
}

/// ```typescript
/// packagesFrom(section: JsonNode | undefined, dev: boolean): LockPackage[]
/// ```
pub fn packages_from(
    _section_1: Option<&serde_json::Value>,
    _dev_2: bool,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packagesFrom")
}

/// ```typescript
/// platformPhp(root: JsonNode, key: string): { constraint: string; line: number } | undefined
/// ```
pub fn platform_php(
    _root_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "platformPhp")
}

/// ```typescript
/// readText(root: string, name: string): Promise<string | undefined>
/// ```
pub fn read_text(_root_1: &str, _name_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// targetVersions(version: string): string[] | undefined
/// ```
pub fn target_versions(_version_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "targetVersions")
}

/// ```typescript
/// judge(requirement: PhpRequirement, target: UpgradeTarget, candidates: readonly string[]): UpgradeIssue | undefined
/// ```
pub fn judge(
    _requirement_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _candidates_3: &[String],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "judge")
}

/// ```typescript
/// callback_312_35(candidate)
/// ```
pub fn judge_callback_312_35(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_312_35")
}

/// ```typescript
/// callback_314_21(outcome)
/// ```
pub fn judge_callback_314_21(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_314_21")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget): Promise<UpgradeIssue[]>
/// ```
pub fn analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// lockIssues(lock: JsonNode, target: UpgradeTarget, candidates: readonly string[]): UpgradeIssue[]
/// ```
pub fn lock_issues(
    _lock_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _candidates_3: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lockIssues")
}

/// ```typescript
/// packageRequirement(declaration: LockPackage): PhpRequirement
/// ```
pub fn package_requirement(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "packageRequirement")
}

/// ```typescript
/// platformIssues(lock: JsonNode, target: UpgradeTarget, candidates: readonly string[]): UpgradeIssue[]
/// ```
pub fn platform_issues(
    _lock_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _candidates_3: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "platformIssues")
}

/// ```typescript
/// manifestIssues(manifestText: string | undefined, target: UpgradeTarget, candidates: readonly string[]): UpgradeIssue[]
/// ```
pub fn manifest_issues(
    _manifest_text_1: Option<&str>,
    _target_2: &serde_json::Value,
    _candidates_3: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "manifestIssues")
}
