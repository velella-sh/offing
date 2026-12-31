//! Scaffold for `src/test-runners/files.ts`.

const SOURCE: &str = "src/test-runners/files.ts";

/// ```typescript
/// readRunnerText(path: string, limit = 1024 * 1024): Promise<string | undefined>
/// ```
pub fn read_runner_text(
    _path_1: &str,
    _limit_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readRunnerText")
}

/// ```typescript
/// callback_7_5()
/// ```
pub fn read_runner_text_callback_7_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_7_5")
}
