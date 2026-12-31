//! Scaffold for `src/agent-drivers/command.ts`.

const SOURCE: &str = "src/agent-drivers/command.ts";

/// ```typescript
/// createCommandAgent(options: CommandAgentOptions): AgentDriver
/// ```
pub fn create_command_agent(
    _options_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createCommandAgent")
}

/// ```typescript
/// detect()
/// ```
pub fn create_command_agent_detect() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detect")
}

/// ```typescript
/// version()
/// ```
pub fn create_command_agent_version() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "version")
}

/// ```typescript
/// run(input)
/// ```
pub fn create_command_agent_run(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_19_34({ resultFile, env })
/// ```
pub fn create_command_agent_run_callback_19_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_34")
}
