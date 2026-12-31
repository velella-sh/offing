//! Scaffold for `src/watch.ts`.

const SOURCE: &str = "src/watch.ts";

/// ```typescript
/// watchStateFile(env: NodeJS.ProcessEnv = process.env): string
/// ```
pub fn watch_state_file(_env_1: Option<&serde_json::Value>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "watchStateFile")
}

/// ```typescript
/// emptySeverities(): Record<Severity, number>
/// ```
pub fn empty_severities() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptySeverities")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// parseSeverityCounts(raw: unknown): Record<Severity, number> | undefined
/// ```
pub fn parse_severity_counts(
    _raw_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseSeverityCounts")
}

/// ```typescript
/// parseSummary(raw: unknown): WatchProjectSummary | undefined
/// ```
pub fn parse_summary(_raw_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseSummary")
}

/// ```typescript
/// parseSummaries(raw: unknown): Record<string, WatchProjectSummary> | undefined
/// ```
pub fn parse_summaries(_raw_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseSummaries")
}

/// ```typescript
/// summarizeFindings(findings: readonly Finding[]): WatchProjectSummary
/// ```
pub fn summarize_findings(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "summarizeFindings")
}

/// ```typescript
/// callback_118_10(finding)
/// ```
pub fn summarize_findings_callback_118_10(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_10")
}

/// ```typescript
/// callback_119_13(deadline): deadline is string
/// ```
pub fn summarize_findings_callback_119_13(
    _deadline_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_119_13")
}

/// ```typescript
/// callback_120_11(left, right)
/// ```
pub fn summarize_findings_callback_120_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_11")
}

/// ```typescript
/// readState(env: NodeJS.ProcessEnv): Promise<WatchState>
/// ```
pub fn read_state(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readState")
}

/// ```typescript
/// callback_133_73(entry)
/// ```
pub fn read_state_callback_133_73(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_73")
}

/// ```typescript
/// callback_134_61(entry)
/// ```
pub fn read_state_callback_134_61(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_61")
}

/// ```typescript
/// writeState(env: NodeJS.ProcessEnv, state: WatchState): Promise<void>
/// ```
pub fn write_state(
    _env_1: &serde_json::Value,
    _state_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeState")
}

/// ```typescript
/// loadWatchBoardState(options: WatchOptions = {}): Promise<WatchBoardState>
/// ```
pub fn load_watch_board_state(
    _options_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadWatchBoardState")
}

/// ```typescript
/// writeWatchSummaries(summaries: Record<string, WatchProjectSummary>, options: WatchOptions = {}): Promise<void>
/// ```
pub fn write_watch_summaries(
    _summaries_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeWatchSummaries")
}

/// ```typescript
/// listWatched(options: WatchOptions = {}): Promise<string[]>
/// ```
pub fn list_watched(_options_1: Option<&serde_json::Value>) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "listWatched")
}

/// ```typescript
/// addWatched(path: string, options: WatchOptions = {}): Promise<boolean>
/// ```
pub fn add_watched(
    _path_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "addWatched")
}

/// ```typescript
/// callback_184_49(left, right)
/// ```
pub fn add_watched_callback_184_49(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_49")
}

/// ```typescript
/// removeWatched(path: string, options: WatchOptions = {}): Promise<boolean>
/// ```
pub fn remove_watched(
    _path_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "removeWatched")
}

/// ```typescript
/// callback_199_37(entry)
/// ```
pub fn remove_watched_callback_199_37(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_37")
}

/// ```typescript
/// callback_200_29(key)
/// ```
pub fn remove_watched_callback_200_29(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_29")
}

/// ```typescript
/// keyOf(project: string, finding: Finding): string
/// ```
pub fn key_of(_project_1: &str, _finding_2: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "keyOf")
}

/// ```typescript
/// runWatch(detectors: readonly Detector[], options: WatchOptions & { weekly?: boolean } = {}): Promise<WatchDigest>
/// ```
pub fn run_watch(
    _detectors_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runWatch")
}

/// ```typescript
/// callback_243_41(key)
/// ```
pub fn run_watch_callback_243_41(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_243_41")
}

/// ```typescript
/// changeLine({ project, finding }: WatchChange): string
/// ```
pub fn change_line(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "changeLine")
}

/// ```typescript
/// renderWatchText(digest: WatchDigest): string
/// ```
pub fn render_watch_text(_digest_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderWatchText")
}
