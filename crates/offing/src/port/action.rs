//! Scaffold for `src/action.ts`.

const SOURCE: &str = "src/action.ts";

/// ```typescript
/// commandValue(value: string): string
/// ```
pub fn command_value(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "commandValue")
}

/// ```typescript
/// commandProperty(value: string): string
/// ```
pub fn command_property(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "commandProperty")
}

/// ```typescript
/// annotationCommand(annotation: GitHubAnnotation): string
/// ```
pub fn annotation_command(_annotation_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "annotationCommand")
}

/// ```typescript
/// callback_65_12(value): value is string
/// ```
pub fn annotation_command_callback_65_12(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_65_12")
}

/// ```typescript
/// readEvent(eventPath?: string): Promise<PullRequestEvent>
/// ```
pub fn read_event(_event_path_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readEvent")
}

/// ```typescript
/// isForkPullRequest(event: PullRequestEvent): boolean
/// ```
pub fn is_fork_pull_request(_event_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isForkPullRequest")
}

/// ```typescript
/// policyFailureNote(outcome: GitHubActionOutcome): string
/// ```
pub fn policy_failure_note(_outcome_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "policyFailureNote")
}

/// ```typescript
/// callback_97_67({ rule })
/// ```
pub fn policy_failure_note_callback_97_67(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_67")
}

/// ```typescript
/// callback_102_70(rule)
/// ```
pub fn policy_failure_note_callback_102_70(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_70")
}

/// ```typescript
/// showAll(): boolean
/// ```
pub fn show_all() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "showAll")
}

/// ```typescript
/// scanCommentBody(outcome: GitHubActionOutcome, unannotated: UnannotatedFindings | undefined, proposal: ProposedBaseline | undefined, forecast: string | undefined, countdown: PullRequestCountdown | undefined, posted?: PostedReviewFindings): string
/// ```
pub fn scan_comment_body(
    _outcome_1: &serde_json::Value,
    _unannotated_2: Option<&serde_json::Value>,
    _proposal_3: Option<&serde_json::Value>,
    _forecast_4: Option<&str>,
    _countdown_5: Option<&serde_json::Value>,
    _posted_6: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scanCommentBody")
}

/// ```typescript
/// callback_118_30(finding)
/// ```
pub fn scan_comment_body_callback_118_30(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_30")
}

/// ```typescript
/// callback_123_53(finding)
/// ```
pub fn scan_comment_body_callback_123_53(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_53")
}

/// ```typescript
/// callback_143_40()
/// ```
pub fn scan_comment_body_callback_143_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_40")
}

/// ```typescript
/// remainingCountdown(countdown: PullRequestCountdown, posted: ReadonlySet<string>): PullRequestCountdown
/// ```
pub fn remaining_countdown(
    _countdown_1: &serde_json::Value,
    _posted_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remainingCountdown")
}

/// ```typescript
/// callback_149_46(finding)
/// ```
pub fn remaining_countdown_callback_149_46(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_46")
}

/// ```typescript
/// callback_153_57(finding)
/// ```
pub fn remaining_countdown_callback_153_57(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_57")
}

/// ```typescript
/// stepSummaryBody(outcome: GitHubActionOutcome, unannotated: UnannotatedFindings | undefined, proposal: ProposedBaseline | undefined, forecast: string | undefined): string
/// ```
pub fn step_summary_body(
    _outcome_1: &serde_json::Value,
    _unannotated_2: Option<&serde_json::Value>,
    _proposal_3: Option<&serde_json::Value>,
    _forecast_4: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stepSummaryBody")
}

/// ```typescript
/// postComment(body: string, ctx: RunContext, forecastOnly = false): Promise<boolean>
/// ```
pub fn post_comment(
    _body_1: &str,
    _ctx_2: &serde_json::Value,
    _forecast_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "postComment")
}

/// ```typescript
/// readCountdown(outcome: GitHubActionOutcome, ctx: RunContext): Promise<PullRequestCountdown | undefined>
/// ```
pub fn read_countdown(
    _outcome_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readCountdown")
}

/// ```typescript
/// publishScanSummaries(outcome: GitHubActionOutcome, ctx: RunContext, proposal: ProposedBaseline | undefined, forecast: string | undefined, posted?: PostedReviewFindings): Promise<void>
/// ```
pub fn publish_scan_summaries(
    _outcome_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
    _proposal_3: Option<&serde_json::Value>,
    _forecast_4: Option<&str>,
    _posted_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishScanSummaries")
}

/// ```typescript
/// updateTrackingIssue(outcome: Awaited<ReturnType<typeof runGitHubAction>>): Promise<void>
/// ```
pub fn update_tracking_issue(_outcome_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "updateTrackingIssue")
}

/// ```typescript
/// postFixSuggestions(outcome: Awaited<ReturnType<typeof runGitHubAction>>, event: PullRequestEvent): Promise<void>
/// ```
pub fn post_fix_suggestions(
    _outcome_1: &serde_json::Value,
    _event_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "postFixSuggestions")
}

/// ```typescript
/// isAnnotationMode(value: string): value is AnnotationMode
/// ```
pub fn is_annotation_mode(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAnnotationMode")
}

/// ```typescript
/// plural(count: number): string
/// ```
pub fn plural(_count_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "plural")
}

/// ```typescript
/// readModeInputs(env: Env): { inputMode: "scan" | "diff"; inputAnnotations: AnnotationMode | undefined }
/// ```
pub fn read_mode_inputs(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readModeInputs")
}

/// ```typescript
/// callback_395_62(name)
/// ```
pub fn read_mode_inputs_callback_395_62(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_395_62")
}

/// ```typescript
/// resolveReportPaths(env: Env, workspace: string): ReportPaths
/// ```
pub fn resolve_report_paths(
    _env_1: &serde_json::Value,
    _workspace_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveReportPaths")
}

/// ```typescript
/// noticeIgnoredInputs(facts: {
///   inputMode: "scan" | "diff";
///   pathPatterns: readonly string[];
///   suggestFixes: boolean;
///   diff: DiffScope | undefined;
///   fork: boolean;
///   inputAnnotations: AnnotationMode | undefined;
///   baseline: string | undefined;
/// }): void
/// ```
pub fn notice_ignored_inputs(_facts_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "noticeIgnoredInputs")
}

/// ```typescript
/// baselineProposalPath(env: Env, workspace: string, root: string, diff: DiffScope | undefined): Promise<string | undefined>
/// ```
pub fn baseline_proposal_path(
    _env_1: &serde_json::Value,
    _workspace_2: &str,
    _root_3: &str,
    _diff_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "baselineProposalPath")
}

/// ```typescript
/// callback_465_69()
/// ```
pub fn baseline_proposal_path_callback_465_69() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_465_69")
}

/// ```typescript
/// scanOptionsFor(ctx: RunContext): Partial<RunOptions>
/// ```
pub fn scan_options_for(_ctx_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanOptionsFor")
}

/// ```typescript
/// sameRepositoryPullRequestBranch(event: PullRequestEvent): string | undefined
/// ```
pub fn same_repository_pull_request_branch(
    _event_1: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "sameRepositoryPullRequestBranch")
}

/// ```typescript
/// policyOptionsFor(ctx: RunContext): Partial<RunOptions>
/// ```
pub fn policy_options_for(_ctx_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "policyOptionsFor")
}

/// ```typescript
/// warnAboutSuppressions(outcome: RunOutcome): void
/// ```
pub fn warn_about_suppressions(_outcome_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "warnAboutSuppressions")
}

/// ```typescript
/// publishOutputs(outcome: RunOutcome): Promise<void>
/// ```
pub fn publish_outputs(_outcome_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishOutputs")
}

/// ```typescript
/// unannotatedNote(outcome: RunOutcome): { count: number } | undefined
/// ```
pub fn unannotated_note(
    _outcome_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "unannotatedNote")
}

/// ```typescript
/// runSummary(outcome: RunOutcome, diff: DiffScope | undefined, scanCount: number | undefined, proposal: ProposedBaseline | undefined): string
/// ```
pub fn run_summary(
    _outcome_1: &serde_json::Value,
    _diff_2: Option<&serde_json::Value>,
    _scan_count_3: Option<f64>,
    _proposal_4: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runSummary")
}

/// ```typescript
/// proposedBaselineFor(outcome: RunOutcome, path: string): ProposedBaseline
/// ```
pub fn proposed_baseline_for(
    _outcome_1: &serde_json::Value,
    _path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposedBaselineFor")
}

/// ```typescript
/// warnAboutStaleData(outcome: RunOutcome): void
/// ```
pub fn warn_about_stale_data(_outcome_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "warnAboutStaleData")
}

/// ```typescript
/// reportGateFailure(outcome: RunOutcome): void
/// ```
pub fn report_gate_failure(_outcome_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportGateFailure")
}

/// ```typescript
/// applyActionSettings(env: Env): Promise<void>
/// ```
pub fn apply_action_settings(_env_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyActionSettings")
}

/// ```typescript
/// prepareRun(env: Env, root: string, workspace: string): Promise<PreparedRun>
/// ```
pub fn prepare_run(
    _env_1: &serde_json::Value,
    _root_2: &str,
    _workspace_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepareRun")
}

/// ```typescript
/// reportOutcome(review: AgentReviewReport, ctx: RunContext, proposeBaselinePath: string | undefined, forecastMonths: number | undefined): Promise<void>
/// ```
pub fn report_outcome(
    _review_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
    _propose_baseline_path_3: Option<&str>,
    _forecast_months_4: Option<f64>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reportOutcome")
}

/// ```typescript
/// publishForecast(outcome: RunOutcome, ctx: RunContext, months?: number): Promise<string | undefined>
/// ```
pub fn publish_forecast(
    _outcome_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
    _months_3: Option<f64>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "publishForecast")
}

/// ```typescript
/// runConfiguredScan(ctx: RunContext): Promise<GitHubActionOutcome>
/// ```
pub fn run_configured_scan(_ctx_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runConfiguredScan")
}

/// ```typescript
/// main(): Promise<void>
/// ```
pub fn main() -> crate::StubResult<()> {
    crate::stub(SOURCE, "main")
}
