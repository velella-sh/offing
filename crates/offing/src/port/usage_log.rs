//! Scaffold for `src/usage-log.ts`.

const SOURCE: &str = "src/usage-log.ts";

/// ```typescript
/// usageLogPath(env: NodeJS.ProcessEnv = process.env): string | undefined
/// ```
pub fn usage_log_path(_env_1: Option<&serde_json::Value>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "usageLogPath")
}

/// ```typescript
/// recordCheck(check: DependencyCheck, env: NodeJS.ProcessEnv = process.env, now: Date = new Date()): Promise<void>
/// ```
pub fn record_check(
    _check_1: &serde_json::Value,
    _env_2: Option<&serde_json::Value>,
    _now_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "recordCheck")
}

/// ```typescript
/// callback_61_33(finding)
/// ```
pub fn record_check_callback_61_33(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_33")
}

/// ```typescript
/// parseEntry(line: string): UsageEntry | undefined
/// ```
pub fn parse_entry(_line_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseEntry")
}

/// ```typescript
/// callback_78_68(id): id is string
/// ```
pub fn parse_entry_callback_78_68(_id_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_78_68")
}

/// ```typescript
/// summarizeUsage(file: string): Promise<UsageSummary>
/// ```
pub fn summarize_usage(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "summarizeUsage")
}

/// ```typescript
/// callback_87_51(error: NodeJS.ErrnoException)
/// ```
pub fn summarize_usage_callback_87_51(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_51")
}

/// ```typescript
/// callback_119_10([purl, item])
/// ```
pub fn summarize_usage_callback_119_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_10")
}

/// ```typescript
/// callback_125_11(a, b)
/// ```
pub fn summarize_usage_callback_125_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_11")
}

/// ```typescript
/// renderUsageText(summary: UsageSummary): string
/// ```
pub fn render_usage_text(_summary_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderUsageText")
}

/// ```typescript
/// callback_145_13(item)
/// ```
pub fn render_usage_text_callback_145_13(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_13")
}
