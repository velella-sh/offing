//! Scaffold for `src/action-auto-merge.ts`.

const SOURCE: &str = "src/action-auto-merge.ts";

/// ```typescript
/// autoMergeRefusal(allowed: readonly string[], evidence: AutoMergeEvidence): string | undefined
/// ```
pub fn auto_merge_refusal(
    _allowed_1: &[String],
    _evidence_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "autoMergeRefusal")
}

/// ```typescript
/// callback_51_33(fixer)
/// ```
pub fn auto_merge_refusal_callback_51_33(
    _fixer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_33")
}

/// ```typescript
/// contributingFixers(plan: FixPlan, allowed: readonly string[], replan: ((fixers: readonly string[]) => Promise<FixPlan>) | undefined): Promise<string[]>
/// ```
pub fn contributing_fixers(
    _plan_1: &serde_json::Value,
    _allowed_2: &[String],
    _replan_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "contributingFixers")
}

/// ```typescript
/// callback_64_47(patch)
/// ```
pub fn contributing_fixers_callback_64_47(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_47")
}

/// ```typescript
/// diffs(from: FixPlan)
/// ```
pub fn contributing_fixers_diffs(
    _from_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diffs")
}

/// ```typescript
/// callback_66_68({ path, diff })
/// ```
pub fn contributing_fixers_diffs_callback_66_68(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_68")
}

/// ```typescript
/// autoMergeAllowList(input: string | undefined, root: string): Promise<string[]>
/// ```
pub fn auto_merge_allow_list(
    _input_1: Option<&str>,
    _root_2: &str,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "autoMergeAllowList")
}

/// ```typescript
/// callback_74_10(fixer)
/// ```
pub fn auto_merge_allow_list_callback_74_10(
    _fixer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_10")
}

/// ```typescript
/// plannedFixers(result: ScanResult, plan: FixPlan, allowed: readonly string[], custom: boolean): Promise<string[]>
/// ```
pub fn planned_fixers(
    _result_1: &crate::types::ScanResult,
    _plan_2: &serde_json::Value,
    _allowed_3: &[String],
    _custom_4: bool,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "plannedFixers")
}

/// ```typescript
/// replan(ids: readonly string[])
/// ```
pub fn planned_fixers_replan(_ids_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replan")
}

/// ```typescript
/// callback_89_21({ id })
/// ```
pub fn planned_fixers_replan_callback_89_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_21")
}

/// ```typescript
/// callback_94_5({ id, replacement })
/// ```
pub fn planned_fixers_callback_94_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_5")
}

/// ```typescript
/// callback_94_89(r)
/// ```
pub fn planned_fixers_callback_94_5_callback_94_89(
    _r_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_89")
}

/// ```typescript
/// callback_96_78(ids)
/// ```
pub fn planned_fixers_callback_96_78(
    _ids_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_78")
}

/// ```typescript
/// requiresChecks(github: AutoMergeGitHub, branch: string): Promise<boolean>
/// ```
pub fn requires_checks(_github_1: &serde_json::Value, _branch_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "requiresChecks")
}

/// ```typescript
/// callback_106_42(rule)
/// ```
pub fn requires_checks_callback_106_42(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_42")
}

/// ```typescript
/// callback_110_50(list)
/// ```
pub fn requires_checks_callback_110_50(
    _list_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_50")
}

/// ```typescript
/// mutate(github: AutoMergeGitHub, operation: "enablePullRequestAutoMerge" | "disablePullRequestAutoMerge", input: Record<string, unknown>): Promise<void>
/// ```
pub fn mutate(
    _github_1: &serde_json::Value,
    _operation_2: &str,
    _input_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "mutate")
}

/// ```typescript
/// disableAutoMerge(github: AutoMergeGitHub, pull: AutoMergePull | undefined, ownedOnly?: { bot: string }): Promise<void>
/// ```
pub fn disable_auto_merge(
    _github_1: &serde_json::Value,
    _pull_2: Option<&serde_json::Value>,
    _owned_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "disableAutoMerge")
}

/// ```typescript
/// enableAutoMerge(github: AutoMergeGitHub, pull: {
///     nodeId: string | undefined;
///     baseBranch: string;
///     window: PullRequestWindow | undefined;
///   }, allowed: readonly string[], evidence: AutoMergeEvidence): Promise<AutoMergeOutcome | undefined>
/// ```
pub fn enable_auto_merge(
    _github_1: &serde_json::Value,
    _pull_2: &serde_json::Value,
    _allowed_3: &[String],
    _evidence_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "enableAutoMerge")
}
