//! Scaffold for `src/agent-drivers/usage.ts`.

const SOURCE: &str = "src/agent-drivers/usage.ts";

/// ```typescript
/// parse(line: string): Record<string, unknown> | undefined
/// ```
pub fn parse(_line_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// anthropic(summary: Record<string, unknown>): Metrics
/// ```
pub fn anthropic(_summary_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "anthropic")
}

/// ```typescript
/// codex(stdout: string): Metrics
/// ```
pub fn codex(_stdout_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "codex")
}

/// ```typescript
/// tokens(models: readonly unknown[], key: "prompt" | "candidates"): number | null
/// ```
pub fn tokens(_models_1: &[serde_json::Value], _key_2: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "tokens")
}

/// ```typescript
/// callback_47_29(model)
/// ```
pub fn tokens_callback_47_29(_model_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_29")
}

/// ```typescript
/// callback_48_37(count)
/// ```
pub fn tokens_callback_48_37(_count_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_37")
}

/// ```typescript
/// callback_49_32(sum, count)
/// ```
pub fn tokens_callback_49_32(
    _sum_1: &serde_json::Value,
    _count_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_32")
}

/// ```typescript
/// readMetrics(name: string, stdout: string): Metrics
/// ```
pub fn read_metrics(_name_1: &str, _stdout_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readMetrics")
}
