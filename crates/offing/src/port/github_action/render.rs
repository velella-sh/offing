//! Scaffold for `src/github-action/render.ts`.

const SOURCE: &str = "src/github-action/render.ts";

/// ```typescript
/// annotationLevel(finding: Finding): GitHubAnnotation["level"]
/// ```
pub fn annotation_level(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "annotationLevel")
}

/// ```typescript
/// annotationFor(finding: Finding): GitHubAnnotation
/// ```
pub fn annotation_for(_finding_1: &crate::types::Finding) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "annotationFor")
}

/// ```typescript
/// callback_38_15(value): value is string
/// ```
pub fn annotation_for_callback_38_15(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_38_15")
}

/// ```typescript
/// renderBadge(result: Pick<ScanResult, "findings" | "data">, expiredFailure = false): string
/// ```
pub fn render_badge(
    _result_1: &serde_json::Value,
    _expired_failure_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderBadge")
}

/// ```typescript
/// renderFailure(outcome: GitHubActionFailure): string | undefined
/// ```
pub fn render_failure(_outcome_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "renderFailure")
}

/// ```typescript
/// cell(text: string): string
/// ```
pub fn cell(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cell")
}

/// ```typescript
/// plural(count: number, noun: string): string
/// ```
pub fn plural(_count_1: f64, _noun_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "plural")
}

/// ```typescript
/// daysBetween(from: string, to: string): number
/// ```
pub fn days_between(_from_1: &str, _to_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "daysBetween")
}

/// ```typescript
/// renderTimeline(findings: readonly Finding[], today = new Date().toISOString().slice(0, 10)): string[]
/// ```
pub fn render_timeline(
    _findings_1: &[crate::types::Finding],
    _today_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderTimeline")
}

/// ```typescript
/// callback_99_42(group)
/// ```
pub fn render_timeline_callback_99_42(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_42")
}

/// ```typescript
/// appendFindingTables(lines: string[], all: readonly Finding[], showAll: boolean): void
/// ```
pub fn append_finding_tables(
    _lines_1: &[String],
    _all_2: &[crate::types::Finding],
    _show_all_3: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendFindingTables")
}

/// ```typescript
/// callback_131_19(left, right)
/// ```
pub fn append_finding_tables_callback_131_19(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_19")
}

/// ```typescript
/// renderOverview(count: number, failed: boolean, gate: SeverityGate, diff: DiffSummary | undefined, packages: readonly PackageScanSummary[] | undefined): string
/// ```
pub fn render_overview(
    _count_1: f64,
    _failed_2: bool,
    _gate_3: &serde_json::Value,
    _diff_4: Option<&serde_json::Value>,
    _packages_5: Option<&[serde_json::Value]>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderOverview")
}

/// ```typescript
/// appendReviewedNotice(lines: string[], reviewed: number): void
/// ```
pub fn append_reviewed_notice(_lines_1: &[String], _reviewed_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendReviewedNotice")
}

/// ```typescript
/// appendFindingSections(lines: string[], findings: readonly Finding[], packages: readonly PackageScanSummary[] | undefined, showAll: boolean): void
/// ```
pub fn append_finding_sections(
    _lines_1: &[String],
    _findings_2: &[crate::types::Finding],
    _packages_3: Option<&[serde_json::Value]>,
    _show_all_4: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendFindingSections")
}

/// ```typescript
/// appendDiffSection(lines: string[], diff: DiffSummary | undefined): void
/// ```
pub fn append_diff_section(
    _lines_1: &[String],
    _diff_2: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendDiffSection")
}

/// ```typescript
/// appendUnannotatedSection(lines: string[], unannotated: UnannotatedFindings | undefined): void
/// ```
pub fn append_unannotated_section(
    _lines_1: &[String],
    _unannotated_2: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendUnannotatedSection")
}

/// ```typescript
/// suppressionRows(suppressions: SuppressionState): SuppressionRow[]
/// ```
pub fn suppression_rows(
    _suppressions_1: &crate::types::SuppressionState,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "suppressionRows")
}

/// ```typescript
/// callback_230_33(ref)
/// ```
pub fn suppression_rows_callback_230_33(
    _ts_ref_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_230_33")
}

/// ```typescript
/// callback_234_34(ref)
/// ```
pub fn suppression_rows_callback_234_34(
    _ts_ref_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_234_34")
}

/// ```typescript
/// appendSuppressionSection(lines: string[], suppressions: SuppressionState | undefined): void
/// ```
pub fn append_suppression_section(
    _lines_1: &[String],
    _suppressions_2: Option<&crate::types::SuppressionState>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendSuppressionSection")
}

/// ```typescript
/// appendDataSection(lines: string[], data: DataInfo | undefined): void
/// ```
pub fn append_data_section(
    _lines_1: &[String],
    _data_2: Option<&crate::types::DataInfo>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendDataSection")
}

/// ```typescript
/// appendTimeline(lines: string[], findings: readonly Finding[], countdown: PullRequestCountdown | undefined): void
/// ```
pub fn append_timeline(
    _lines_1: &[String],
    _findings_2: &[crate::types::Finding],
    _countdown_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendTimeline")
}

/// ```typescript
/// renderSummary(findings: readonly Finding[], failed: boolean, gate: SeverityGate, data: DataInfo | undefined, suppressions?: SuppressionState, diff?: DiffSummary, packages?: readonly PackageScanSummary[], unannotated?: UnannotatedFindings, agent?: AgentIntroducedFindings, countdown?: PullRequestCountdown, reviewed = 0, showAll = false): string
/// ```
#[allow(clippy::too_many_arguments)]
pub fn render_summary(
    _findings_1: &[crate::types::Finding],
    _failed_2: bool,
    _gate_3: &serde_json::Value,
    _data_4: Option<&crate::types::DataInfo>,
    _suppressions_5: Option<&crate::types::SuppressionState>,
    _diff_6: Option<&serde_json::Value>,
    _packages_7: Option<&[serde_json::Value]>,
    _unannotated_8: Option<&serde_json::Value>,
    _agent_9: Option<&serde_json::Value>,
    _countdown_10: Option<&serde_json::Value>,
    _reviewed_11: Option<&serde_json::Value>,
    _show_all_12: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderSummary")
}

/// ```typescript
/// limitPullRequestComment(body: string, compact: () => string): string
/// ```
pub fn limit_pull_request_comment(
    _body_1: &str,
    _compact_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "limitPullRequestComment")
}

/// ```typescript
/// compactPullRequestComment(findings: readonly Finding[], failed: boolean, gate: SeverityGate, countdown?: PullRequestCountdown, reviewed = 0): string
/// ```
pub fn compact_pull_request_comment(
    _findings_1: &[crate::types::Finding],
    _failed_2: bool,
    _gate_3: &serde_json::Value,
    _countdown_4: Option<&serde_json::Value>,
    _reviewed_5: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "compactPullRequestComment")
}

/// ```typescript
/// renderComment(findings: readonly Finding[], failed: boolean, gate: SeverityGate, data: DataInfo | undefined, suppressions?: SuppressionState, diff?: DiffSummary, packages?: readonly PackageScanSummary[], unannotated?: UnannotatedFindings, agent?: AgentIntroducedFindings, countdown?: PullRequestCountdown, reviewed = 0, showAll = false): string
/// ```
#[allow(clippy::too_many_arguments)]
pub fn render_comment(
    _findings_1: &[crate::types::Finding],
    _failed_2: bool,
    _gate_3: &serde_json::Value,
    _data_4: Option<&crate::types::DataInfo>,
    _suppressions_5: Option<&crate::types::SuppressionState>,
    _diff_6: Option<&serde_json::Value>,
    _packages_7: Option<&[serde_json::Value]>,
    _unannotated_8: Option<&serde_json::Value>,
    _agent_9: Option<&serde_json::Value>,
    _countdown_10: Option<&serde_json::Value>,
    _reviewed_11: Option<&serde_json::Value>,
    _show_all_12: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderComment")
}

/// ```typescript
/// callback_370_40()
/// ```
pub fn render_comment_callback_370_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_370_40")
}
