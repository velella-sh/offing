//! Scaffold for `src/github-action/scan.ts`.

const SOURCE: &str = "src/github-action/scan.ts";

/// ```typescript
/// prefixPath(prefix: string, path: string): string
/// ```
pub fn prefix_path(_prefix_1: &str, _path_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "prefixPath")
}

/// ```typescript
/// relocateFinding(finding: Finding, prefix: string): Finding
/// ```
pub fn relocate_finding(
    _finding_1: &crate::types::Finding,
    _prefix_2: &str,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "relocateFinding")
}

/// ```typescript
/// callback_42_38(usage)
/// ```
pub fn relocate_finding_callback_42_38(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_38")
}

/// ```typescript
/// relocateSuppressionRef(ref: SuppressionRef, prefix: string): SuppressionRef
/// ```
pub fn relocate_suppression_ref(
    _ts_ref_1: &crate::types::SuppressionRef,
    _prefix_2: &str,
) -> crate::StubResult<crate::types::SuppressionRef> {
    crate::stub(SOURCE, "relocateSuppressionRef")
}

/// ```typescript
/// mergeSuppressions(states: readonly SuppressionState[]): SuppressionState | undefined
/// ```
pub fn merge_suppressions(
    _states_1: &[crate::types::SuppressionState],
) -> crate::StubResult<Option<crate::types::SuppressionState>> {
    crate::stub(SOURCE, "mergeSuppressions")
}

/// ```typescript
/// callback_61_31(sum, state)
/// ```
pub fn merge_suppressions_callback_61_31(
    _sum_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_31")
}

/// ```typescript
/// callback_64_30(state)
/// ```
pub fn merge_suppressions_callback_64_30(
    _state_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_30")
}

/// ```typescript
/// callback_65_29(state)
/// ```
pub fn merge_suppressions_callback_65_29(
    _state_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_29")
}

/// ```typescript
/// scanOneRoot(root: string, options: Pick<
///     GitHubActionOptions,
///     "sbom" | "image" | "baselinePath" | "today" | "baselineWarnDays" | "onExpired" | "minSupportDays"
///   >): Promise<ScanRequestOutcome>
/// ```
pub fn scan_one_root(
    _root_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanOneRoot")
}

/// ```typescript
/// callback_85_12(error: unknown)
/// ```
pub fn scan_one_root_callback_85_12(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_12")
}

/// ```typescript
/// diffAttribution(root: string, range: string, options: GitHubActionOptions)
/// ```
pub fn diff_attribution(
    _root_1: &str,
    _range_2: &str,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diffAttribution")
}

/// ```typescript
/// scanDiffMode(root: string, options: GitHubActionOptions, compare: typeof diffWithBuiltIns): Promise<ScanOutcome>
/// ```
pub fn scan_diff_mode(
    _root_1: &str,
    _options_2: &serde_json::Value,
    _compare_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanDiffMode")
}

/// ```typescript
/// scanPathsMode(root: string, options: GitHubActionOptions, paths: readonly string[]): Promise<ScanOutcome>
/// ```
pub fn scan_paths_mode(
    _root_1: &str,
    _options_2: &serde_json::Value,
    _paths_3: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanPathsMode")
}

/// ```typescript
/// callback_158_50(finding)
/// ```
pub fn scan_paths_mode_callback_158_50(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_158_50")
}

/// ```typescript
/// callback_161_47(finding)
/// ```
pub fn scan_paths_mode_callback_161_47(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_47")
}

/// ```typescript
/// callback_162_59(line)
/// ```
pub fn scan_paths_mode_callback_162_59(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_59")
}

/// ```typescript
/// callback_166_60(ref)
/// ```
pub fn scan_paths_mode_callback_166_60(
    _ts_ref_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_60")
}

/// ```typescript
/// callback_167_58(ref)
/// ```
pub fn scan_paths_mode_callback_167_58(
    _ts_ref_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_58")
}

/// ```typescript
/// callback_173_20(left, right)
/// ```
pub fn scan_paths_mode_callback_173_20(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_20")
}

/// ```typescript
/// scanInMode(root: string, options: GitHubActionOptions, compare: typeof diffWithBuiltIns = diffWithBuiltIns): Promise<ScanOutcome>
/// ```
pub fn scan_in_mode(
    _root_1: &str,
    _options_2: &serde_json::Value,
    _compare_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanInMode")
}
