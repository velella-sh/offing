//! Scaffold for `src/fix-show.ts`.

const SOURCE: &str = "src/fix-show.ts";

/// ```typescript
/// diffChanges(diff: string): ShowLine[]
/// ```
pub fn diff_changes(_diff_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "diffChanges")
}

/// ```typescript
/// location(refusal: FixRefusal): string
/// ```
pub fn location(_refusal_1: &crate::types::FixRefusal) -> crate::StubResult<String> {
    crate::stub(SOURCE, "location")
}

/// ```typescript
/// buildShowLines(plan: FixPlan, counts: ShowCounts): ShowLine[]
/// ```
pub fn build_show_lines(
    _plan_1: &serde_json::Value,
    _counts_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "buildShowLines")
}

/// ```typescript
/// paint(text: string, style: Style, color: boolean): string
/// ```
pub fn paint(
    _text_1: &str,
    _style_2: &serde_json::Value,
    _color_3: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "paint")
}

/// ```typescript
/// renderShowStatic(plan: FixPlan, counts: ShowCounts, color = false): string
/// ```
pub fn render_show_static(
    _plan_1: &serde_json::Value,
    _counts_2: &serde_json::Value,
    _color_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderShowStatic")
}

/// ```typescript
/// callback_107_10(line)
/// ```
pub fn render_show_static_callback_107_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_10")
}

/// ```typescript
/// defaultIo(): ShowIo
/// ```
pub fn default_io() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "defaultIo")
}

/// ```typescript
/// write(text)
/// ```
pub fn default_io_write(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// sleep(ms)
/// ```
pub fn default_io_sleep(_ms_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sleep")
}

/// ```typescript
/// callback_132_32(done)
/// ```
pub fn default_io_sleep_callback_132_32(
    _done_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_32")
}

/// ```typescript
/// now()
/// ```
pub fn default_io_now() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "now")
}

/// ```typescript
/// playFixShow(plan: FixPlan, counts: ShowCounts, options: ShowOptions = {}): Promise<void>
/// ```
pub fn play_fix_show(
    _plan_1: &serde_json::Value,
    _counts_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "playFixShow")
}

/// ```typescript
/// typeLines(lines: readonly ShowLine[], io: ShowIo, color: boolean): Promise<void>
/// ```
pub fn type_lines(
    _lines_1: &[serde_json::Value],
    _io_2: &serde_json::Value,
    _color_3: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "typeLines")
}

/// ```typescript
/// callback_155_35(line)
/// ```
pub fn type_lines_callback_155_35(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_35")
}

/// ```typescript
/// callback_155_64(sum, line)
/// ```
pub fn type_lines_callback_155_64(
    _sum_1: &serde_json::Value,
    _line_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_64")
}

/// ```typescript
/// overtime(): boolean
/// ```
pub fn type_lines_overtime() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "overtime")
}

/// ```typescript
/// typeText(line: ShowLine, io: ShowIo, color: boolean, pace: { charMs: number; chunk: number; overtime: () => boolean }): Promise<boolean>
/// ```
pub fn type_text(
    _line_1: &serde_json::Value,
    _io_2: &serde_json::Value,
    _color_3: bool,
    _pace_4: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "typeText")
}

/// ```typescript
/// countFindingsAfter(root: string, patches: readonly FilePatch[], options: { noCache?: boolean } = {}): Promise<number>
/// ```
pub fn count_findings_after(
    _root_1: &str,
    _patches_2: &[crate::types::FilePatch],
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "countFindingsAfter")
}

/// ```typescript
/// filter(source)
/// ```
pub fn count_findings_after_filter(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "filter")
}
