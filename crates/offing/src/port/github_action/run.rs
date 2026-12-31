//! Scaffold for `src/github-action/run.ts`.

const SOURCE: &str = "src/github-action/run.ts";

/// ```typescript
/// scansWholeRepository(options: GitHubActionOptions): boolean
/// ```
pub fn scans_whole_repository(_options_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "scansWholeRepository")
}

/// ```typescript
/// sarifCategory(options: GitHubActionOptions, root: string): string
/// ```
pub fn sarif_category(_options_1: &serde_json::Value, _root_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "sarifCategory")
}

/// ```typescript
/// callback_30_47(path)
/// ```
pub fn sarif_category_callback_30_47(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_47")
}

/// ```typescript
/// writeReports(options: GitHubActionOptions, result: ScanResult, scanned: ScanOutcome, policy: LifecyclePolicy | undefined, today: string, rules: readonly PolicyRule[]): Promise<{ reportPath: string; sarifPath?: string; sarifUploadPath?: string }>
/// ```
pub fn write_reports(
    _options_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _scanned_3: &serde_json::Value,
    _policy_4: Option<&crate::types::LifecyclePolicy>,
    _today_5: &str,
    _rules_6: &[crate::types::PolicyRule],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "writeReports")
}

/// ```typescript
/// callback_61_57({ id })
/// ```
pub fn write_reports_callback_61_57(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_57")
}

/// ```typescript
/// callback_62_43({ id })
/// ```
pub fn write_reports_callback_62_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_43")
}

/// ```typescript
/// writeBadge(options: GitHubActionOptions, result: ScanResult, expiredFailure: boolean): Promise<{ badgePath?: string; badgeSvgPath?: string }>
/// ```
pub fn write_badge(
    _options_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _expired_failure_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "writeBadge")
}

/// ```typescript
/// selectAnnotations(findings: readonly Finding[], scope: AnnotationScope, changed: ReadonlyMap<string, readonly LineRange[]> | undefined): { annotated: readonly Finding[]; unannotated: number }
/// ```
pub fn select_annotations(
    _findings_1: &[crate::types::Finding],
    _scope_2: &serde_json::Value,
    _changed_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectAnnotations")
}

/// ```typescript
/// planAnnotations(root: string, options: GitHubActionOptions, result: ScanResult): Promise<{
///   annotations: GitHubActionOutcome["annotations"];
///   unannotated: number;
///   suggestions: GitHubActionOutcome["suggestions"];
/// }>
/// ```
pub fn plan_annotations(
    _root_1: &str,
    _options_2: &serde_json::Value,
    _result_3: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planAnnotations")
}

/// ```typescript
/// runGitHubAction(options: GitHubActionOptions): Promise<GitHubActionOutcome>
/// ```
pub fn run_git_hub_action(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runGitHubAction")
}
