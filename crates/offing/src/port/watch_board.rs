//! Scaffold for `src/watch-board.ts`.

const SOURCE: &str = "src/watch-board.ts";

/// ```typescript
/// trendAgainst(current: number, previous: number | undefined): WatchTrend
/// ```
pub fn trend_against(
    _current_1: f64,
    _previous_2: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "trendAgainst")
}

/// ```typescript
/// compareBoardSummaries(left: { project: string; summary: WatchProjectSummary }, right: { project: string; summary: WatchProjectSummary }): number
/// ```
pub fn compare_board_summaries(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareBoardSummaries")
}

/// ```typescript
/// severityBars(bySeverity: Record<Severity, number>, options: { color?: boolean } = {}): string
/// ```
pub fn severity_bars(
    _by_severity_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "severityBars")
}

/// ```typescript
/// rankWatchBoard(scanned: Array<{ project: string; summary: WatchProjectSummary }>, previous: Readonly<Record<string, WatchProjectSummary>>): WatchBoardRow[]
/// ```
pub fn rank_watch_board(
    _scanned_1: &[serde_json::Value],
    _previous_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rankWatchBoard")
}

/// ```typescript
/// callback_107_22(entry, index)
/// ```
pub fn rank_watch_board_callback_107_22(
    _entry_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_22")
}

/// ```typescript
/// runWatchBoard(detectors: readonly Detector[], options: WatchOptions = {}): Promise<WatchBoard>
/// ```
pub fn run_watch_board(
    _detectors_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runWatchBoard")
}

/// ```typescript
/// renderWatchBoardText(board: WatchBoard, options: { color?: boolean } = {}): string
/// ```
pub fn render_watch_board_text(
    _board_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderWatchBoardText")
}

/// ```typescript
/// callback_162_53(row)
/// ```
pub fn render_watch_board_text_callback_162_53(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_53")
}

/// ```typescript
/// callback_165_25(row)
/// ```
pub fn render_watch_board_text_callback_165_25(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_25")
}

/// ```typescript
/// callback_167_57(row)
/// ```
pub fn render_watch_board_text_callback_167_57(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_57")
}

/// ```typescript
/// visibleLength(text: string): number
/// ```
pub fn visible_length(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "visibleLength")
}

/// ```typescript
/// padVisible(text: string, width: number): string
/// ```
pub fn pad_visible(_text_1: &str, _width_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "padVisible")
}
