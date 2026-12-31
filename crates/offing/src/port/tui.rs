//! Scaffold for `src/tui.ts`.

const SOURCE: &str = "src/tui.ts";

/// ```typescript
/// canBrowse(input: { isTTY?: boolean }, output: { isTTY?: boolean }): boolean
/// ```
pub fn can_browse(
    _input_1: &serde_json::Value,
    _output_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "canBrowse")
}

/// ```typescript
/// down(state, count)
/// ```
pub fn down(
    _state_1: &serde_json::Value,
    _count_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "down")
}

/// ```typescript
/// j(state, count)
/// ```
pub fn j(
    _state_1: &serde_json::Value,
    _count_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "j")
}

/// ```typescript
/// up(state)
/// ```
pub fn up(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "up")
}

/// ```typescript
/// k(state)
/// ```
pub fn k(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "k")
}

/// ```typescript
/// return(state)
/// ```
pub fn ts_return(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "return")
}

/// ```typescript
/// right(state)
/// ```
pub fn right(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "right")
}

/// ```typescript
/// o(state)
/// ```
pub fn o(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "o")
}

/// ```typescript
/// o(state)
/// ```
pub fn o_2(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "o")
}

/// ```typescript
/// escape(state)
/// ```
pub fn escape(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "escape")
}

/// ```typescript
/// b(state)
/// ```
pub fn b(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "b")
}

/// ```typescript
/// left(state)
/// ```
pub fn left(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "left")
}

/// ```typescript
/// reduce(state: BrowserState, key: Key, count: number): BrowserState
/// ```
pub fn reduce(
    _state_1: &serde_json::Value,
    _key_2: &serde_json::Value,
    _count_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reduce")
}

/// ```typescript
/// location(finding: Finding): string
/// ```
pub fn location(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "location")
}

/// ```typescript
/// renderList(result: ScanResult, selected: number): string
/// ```
pub fn render_list(
    _result_1: &crate::types::ScanResult,
    _selected_2: f64,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderList")
}

/// ```typescript
/// callback_70_27(finding, index)
/// ```
pub fn render_list_callback_70_27(
    _finding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_27")
}

/// ```typescript
/// renderDetail(finding: Finding): string
/// ```
pub fn render_detail(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDetail")
}

/// ```typescript
/// editorCommand(root: string, finding: Finding, env: NodeJS.ProcessEnv = process.env): { command: string; args: string[] } | undefined
/// ```
pub fn editor_command(
    _root_1: &str,
    _finding_2: &crate::types::Finding,
    _env_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "editorCommand")
}

/// ```typescript
/// browseFindings(result: ScanResult, io: { input: NodeJS.ReadStream; output: NodeJS.WriteStream; env?: NodeJS.ProcessEnv }): Promise<void>
/// ```
pub fn browse_findings(
    _result_1: &crate::types::ScanResult,
    _io_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "browseFindings")
}

/// ```typescript
/// draw(state: BrowserState): void
/// ```
pub fn browse_findings_draw(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "draw")
}

/// ```typescript
/// callback_128_27(done)
/// ```
pub fn browse_findings_callback_128_27(
    _done_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_27")
}

/// ```typescript
/// onKey(_text: string | undefined, key: Key | undefined): void
/// ```
pub fn browse_findings_callback_128_27_on_key(
    _text_1: Option<&str>,
    _key_2: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "onKey")
}
