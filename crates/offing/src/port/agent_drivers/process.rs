//! Scaffold for `src/agent-drivers/process.ts`.

const SOURCE: &str = "src/agent-drivers/process.ts";

/// ```typescript
/// truncate(value: string): string
/// ```
pub fn truncate(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "truncate")
}

/// ```typescript
/// terminate(child: ChildProcess): void
/// ```
pub fn terminate(_child_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "terminate")
}

/// ```typescript
/// callback_31_67()
/// ```
pub fn terminate_callback_31_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_67")
}

/// ```typescript
/// runShell(command: string, options: RunOptions): Promise<AgentRunOutput>
/// ```
pub fn run_shell(
    _command_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runShell")
}

/// ```typescript
/// runProcess(executable: string, args: readonly string[], options: RunOptions, shell = false): Promise<AgentRunOutput>
/// ```
pub fn run_process(
    _executable_1: &str,
    _args_2: &[String],
    _options_3: &serde_json::Value,
    _shell_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runProcess")
}

/// ```typescript
/// callback_51_22(resolve)
/// ```
pub fn run_process_callback_51_22(
    _resolve_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_22")
}

/// ```typescript
/// callback_59_29()
/// ```
pub fn run_process_callback_51_22_callback_59_29() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_29")
}

/// ```typescript
/// bound(value: string, chunk: string): string
/// ```
pub fn run_process_callback_51_22_bound(
    _value_1: &str,
    _chunk_2: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "bound")
}

/// ```typescript
/// callback_68_49(chunk: string)
/// ```
pub fn run_process_callback_51_22_callback_68_49(
    _chunk_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_49")
}

/// ```typescript
/// callback_71_49(chunk: string)
/// ```
pub fn run_process_callback_51_22_callback_71_49(
    _chunk_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_49")
}

/// ```typescript
/// callback_74_30()
/// ```
pub fn run_process_callback_51_22_callback_74_30() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_30")
}

/// ```typescript
/// callback_78_25(error)
/// ```
pub fn run_process_callback_51_22_callback_78_25(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_25")
}

/// ```typescript
/// callback_81_25(exitCode, signal)
/// ```
pub fn run_process_callback_51_22_callback_81_25(
    _exit_code_1: &serde_json::Value,
    _signal_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_25")
}
