//! Scaffold for `src/agent-instructions.ts`.

const SOURCE: &str = "src/agent-instructions.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn agent_file_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// withAgentSection(existing: string | undefined): SectionUpdate
/// ```
pub fn with_agent_section(_existing_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withAgentSection")
}

/// ```typescript
/// updateSection(existing: string | undefined, block: string, begin: string, end: string): SectionUpdate
/// ```
pub fn update_section(
    _existing_1: Option<&str>,
    _block_2: &str,
    _begin_3: &str,
    _end_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "updateSection")
}

/// ```typescript
/// renderDiff(file: string, before: string, after: string): string
/// ```
pub fn render_diff(_file_1: &str, _before_2: &str, _after_3: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDiff")
}

/// ```typescript
/// callback_97_17(line)
/// ```
pub fn render_diff_callback_97_17(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_17")
}

/// ```typescript
/// callback_98_20(line)
/// ```
pub fn render_diff_callback_98_20(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_20")
}

/// ```typescript
/// callback_99_18(line)
/// ```
pub fn render_diff_callback_99_18(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_18")
}

/// ```typescript
/// callback_100_17(line)
/// ```
pub fn render_diff_callback_100_17(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_17")
}
