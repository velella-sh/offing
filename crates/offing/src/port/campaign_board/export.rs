//! Scaffold for `src/campaign-board/export.ts`.

const SOURCE: &str = "src/campaign-board/export.ts";

/// ```typescript
/// template(name: string): Promise<string>
/// ```
pub fn template(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "template")
}

/// ```typescript
/// describeProjection(summary: Board["summary"]): string
/// ```
pub fn describe_projection(_summary_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describeProjection")
}

/// ```typescript
/// page(source: string, { summary, activity }: Board): string
/// ```
pub fn page(_source_1: &str, _binding_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "page")
}

/// ```typescript
/// requireNewDirectory(directory: string): Promise<void>
/// ```
pub fn require_new_directory(_directory_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "requireNewDirectory")
}

/// ```typescript
/// writeSource(board: Board, directory: string, config: string, index: string): Promise<void>
/// ```
pub fn write_source(
    _board_1: &serde_json::Value,
    _directory_2: &str,
    _config_3: &str,
    _index_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeSource")
}

/// ```typescript
/// write(path: string, data: string)
/// ```
pub fn write_source_write(_path_1: &str, _data_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "write")
}

/// ```typescript
/// writeNewDirectory(directory: string, fill: (staging: string) => Promise<void>): Promise<void>
/// ```
pub fn write_new_directory(
    _directory_1: &str,
    _fill_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeNewDirectory")
}

/// ```typescript
/// writeCampaignBoard(state: CampaignState, directory: string): Promise<void>
/// ```
pub fn write_campaign_board(
    _state_1: &serde_json::Value,
    _directory_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeCampaignBoard")
}

/// ```typescript
/// callback_92_38(staging)
/// ```
pub fn write_campaign_board_callback_92_38(
    _staging_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_38")
}
