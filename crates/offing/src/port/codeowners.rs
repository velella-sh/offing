//! Scaffold for `src/codeowners.ts`.

const SOURCE: &str = "src/codeowners.ts";

/// ```typescript
/// escapeRegExp(text: string): string
/// ```
pub fn escape_reg_exp(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeRegExp")
}

/// ```typescript
/// patternToRegExp(pattern: string): RegExp
/// ```
pub fn pattern_to_reg_exp(_pattern_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "patternToRegExp")
}

/// ```typescript
/// callback_39_20(segment, index)
/// ```
pub fn pattern_to_reg_exp_callback_39_20(
    _segment_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_20")
}

/// ```typescript
/// callback_46_12(character)
/// ```
pub fn pattern_to_reg_exp_callback_39_20_callback_46_12(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_12")
}

/// ```typescript
/// parseCodeowners(text: string, host: "github" | "gitlab" = "github"): CodeownersRule[]
/// ```
pub fn parse_codeowners(
    _text_1: &str,
    _host_2: Option<&str>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseCodeowners")
}

/// ```typescript
/// callback_78_20(rule)
/// ```
pub fn parse_codeowners_callback_78_20(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_20")
}

/// ```typescript
/// ownersOf(rules: readonly CodeownersRule[], path: string): string[]
/// ```
pub fn owners_of(_rules_1: &[serde_json::Value], _path_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ownersOf")
}

/// ```typescript
/// groupByOwner(result: Pick<ScanResult, "root" | "findings">, rules: readonly CodeownersRule[], codeowners: string | null): OwnerGroups
/// ```
pub fn group_by_owner(
    _result_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _codeowners_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupByOwner")
}

/// ```typescript
/// callback_108_10([owner, findings])
/// ```
pub fn group_by_owner_callback_108_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_10")
}

/// ```typescript
/// callback_109_11(left, right)
/// ```
pub fn group_by_owner_callback_109_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_11")
}

/// ```typescript
/// groupScanByOwner(result: Pick<ScanResult, "root" | "findings">): Promise<OwnerGroups>
/// ```
pub fn group_scan_by_owner(_result_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupScanByOwner")
}

/// ```typescript
/// renderOwnerGroupsText(groups: OwnerGroups): string
/// ```
pub fn render_owner_groups_text(_groups_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderOwnerGroupsText")
}

/// ```typescript
/// callback_128_51(group)
/// ```
pub fn render_owner_groups_text_callback_128_51(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_51")
}

/// ```typescript
/// section(title: string, findings: Finding[]): void
/// ```
pub fn render_owner_groups_text_section(
    _title_1: &str,
    _findings_2: &[crate::types::Finding],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "section")
}
