//! Scaffold for `src/action-tracking-issue.ts`.

const SOURCE: &str = "src/action-tracking-issue.ts";

/// ```typescript
/// callback_73_49(severity, index)
/// ```
pub fn callback_73_49(
    _severity_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_49")
}

/// ```typescript
/// cell(text: string): string
/// ```
pub fn cell(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cell")
}

/// ```typescript
/// toTrackingFinding(finding: Finding): TrackingFinding
/// ```
pub fn to_tracking_finding(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toTrackingFinding")
}

/// ```typescript
/// isTrackingFinding(value: unknown): value is TrackingFinding
/// ```
pub fn is_tracking_finding(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTrackingFinding")
}

/// ```typescript
/// readTrackingSnapshot(body: string): TrackingSnapshot | undefined
/// ```
pub fn read_tracking_snapshot(_body_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readTrackingSnapshot")
}

/// ```typescript
/// isDatedFinding(finding: TrackingFinding): finding is DatedTrackingFinding
/// ```
pub fn is_dated_finding(_finding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDatedFinding")
}

/// ```typescript
/// encodeSnapshot(findings: readonly TrackingFinding[], today: string): string
/// ```
pub fn encode_snapshot(
    _findings_1: &[serde_json::Value],
    _today_2: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "encodeSnapshot")
}

/// ```typescript
/// compareFindings(left: TrackingFinding, right: TrackingFinding): number
/// ```
pub fn compare_findings(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareFindings")
}

/// ```typescript
/// repositoryPath(finding: TrackingFinding, options: TrackingIssueOptions): string
/// ```
pub fn repository_path(
    _finding_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repositoryPath")
}

/// ```typescript
/// encodePath(path: string): string
/// ```
pub fn encode_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "encodePath")
}

/// ```typescript
/// locationLabel(finding: TrackingFinding, options: TrackingIssueOptions, link: boolean): string
/// ```
pub fn location_label(
    _finding_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _link_3: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "locationLabel")
}

/// ```typescript
/// renderChanges(previous: TrackingSnapshot | undefined, added: readonly TrackingFinding[], resolved: readonly TrackingFinding[], options: TrackingIssueOptions): string[]
/// ```
pub fn render_changes(
    _previous_1: Option<&serde_json::Value>,
    _added_2: &[serde_json::Value],
    _resolved_3: &[serde_json::Value],
    _options_4: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderChanges")
}

/// ```typescript
/// datedTable(dated: readonly DatedTrackingFinding[], options: TrackingIssueOptions): string[]
/// ```
pub fn dated_table(
    _dated_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "datedTable")
}

/// ```typescript
/// undatedTable(undated: readonly TrackingFinding[], options: TrackingIssueOptions): string[]
/// ```
pub fn undated_table(
    _undated_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "undatedTable")
}

/// ```typescript
/// renderFindings(findings: readonly TrackingFinding[], options: TrackingIssueOptions, shown = findings.length): string[]
/// ```
pub fn render_findings(
    _findings_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
    _shown_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderFindings")
}

/// ```typescript
/// callback_244_34(finding)
/// ```
pub fn render_findings_callback_244_34(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_244_34")
}

/// ```typescript
/// callback_246_5(finding)
/// ```
pub fn render_findings_callback_246_5(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_246_5")
}

/// ```typescript
/// renderTrackingIssue(findings: readonly Finding[], previous: TrackingSnapshot | undefined, options: TrackingIssueOptions): string
/// ```
pub fn render_tracking_issue(
    _findings_1: &[crate::types::Finding],
    _previous_2: Option<&serde_json::Value>,
    _options_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderTrackingIssue")
}

/// ```typescript
/// callback_276_48(finding)
/// ```
pub fn render_tracking_issue_callback_276_48(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_276_48")
}

/// ```typescript
/// callback_277_42(finding)
/// ```
pub fn render_tracking_issue_callback_277_42(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_277_42")
}

/// ```typescript
/// callback_278_32(finding)
/// ```
pub fn render_tracking_issue_callback_278_32(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_278_32")
}

/// ```typescript
/// callback_279_54(finding)
/// ```
pub fn render_tracking_issue_callback_279_54(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_279_54")
}

/// ```typescript
/// render(shown: number): string
/// ```
pub fn render_tracking_issue_render(_shown_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "render")
}

/// ```typescript
/// trackingIssueEventAllowed(eventName: string | undefined): boolean
/// ```
pub fn tracking_issue_event_allowed(_event_name_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "trackingIssueEventAllowed")
}

/// ```typescript
/// githubRequest(target: TrackingIssueTarget, method: string, path: string, body?: unknown): Promise<unknown>
/// ```
pub fn github_request(
    _target_1: &serde_json::Value,
    _method_2: &str,
    _path_3: &str,
    _body_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubRequest")
}

/// ```typescript
/// findMarkedIssue<Issue extends GitHubIssue>(loadPage: (page: number) => Promise<Issue[]>, marker: string, owns: (candidate: Issue) => boolean = () => true): Promise<{ issue?: Issue; exhausted: boolean }>
/// ```
pub fn find_marked_issue(
    _load_page_1: &serde_json::Value,
    _marker_2: &str,
    _owns_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findMarkedIssue")
}

/// ```typescript
/// callback_332_41()
/// ```
pub fn find_marked_issue_callback_332_41() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_332_41")
}

/// ```typescript
/// callback_337_7(candidate)
/// ```
pub fn find_marked_issue_callback_337_7(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_337_7")
}

/// ```typescript
/// findTrackingIssue(target: TrackingIssueTarget): Promise<GitHubIssue | undefined>
/// ```
pub fn find_tracking_issue(
    _target_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "findTrackingIssue")
}

/// ```typescript
/// callback_348_5(page)
/// ```
pub fn find_tracking_issue_callback_348_5(
    _page_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_348_5")
}

/// ```typescript
/// upsertTrackingIssue(target: TrackingIssueTarget, findings: readonly Finding[], today: string): Promise<TrackingIssueAction>
/// ```
pub fn upsert_tracking_issue(
    _target_1: &serde_json::Value,
    _findings_2: &[crate::types::Finding],
    _today_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "upsertTrackingIssue")
}
