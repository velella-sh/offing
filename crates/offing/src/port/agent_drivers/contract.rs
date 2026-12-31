//! Scaffold for `src/agent-drivers/contract.ts`.

const SOURCE: &str = "src/agent-drivers/contract.ts";

/// ```typescript
/// makeResult(driver: AgentResult["driver"], output: AgentRunOutput, filesTouched: string[] = [], usage: AgentUsage = { ...unknownUsage }, turns: number | null = null): AgentResult
/// ```
pub fn make_result(
    _driver_1: &serde_json::Value,
    _output_2: &serde_json::Value,
    _files_touched_3: Option<&[String]>,
    _usage_4: Option<&serde_json::Value>,
    _turns_5: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "makeResult")
}

/// ```typescript
/// withRunFiles<T>(input: AgentRunInput, run: (files: { promptFile: string; resultFile: string; env: Record<string, string> }) => Promise<T>): Promise<T>
/// ```
pub fn with_run_files(
    _input_1: &serde_json::Value,
    _run_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withRunFiles")
}
