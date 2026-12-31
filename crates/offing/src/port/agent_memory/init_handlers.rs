//! Scaffold for `src/agent-memory/init-handlers.ts`.

const SOURCE: &str = "src/agent-memory/init-handlers.ts";

/// ```typescript
/// memorySection(items: readonly Suggestion[]): string
/// ```
pub fn memory_section(_items_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "memorySection")
}

/// ```typescript
/// callback_13_5({ ruleId, sessions, title, replacement, source })
/// ```
pub fn memory_section_callback_13_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_5")
}

/// ```typescript
/// assertDirectory(root: string): Promise<void>
/// ```
pub fn assert_directory(_root_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertDirectory")
}

/// ```typescript
/// callback_20_39()
/// ```
pub fn assert_directory_callback_20_39() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_39")
}

/// ```typescript
/// enableAgentMemory(root: string, dryRun: boolean, env = process.env): Promise<string>
/// ```
pub fn enable_agent_memory(
    _root_1: &str,
    _dry_run_2: bool,
    _env_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "enableAgentMemory")
}

/// ```typescript
/// clearAgentMemory(root: string, dryRun: boolean, env = process.env): Promise<string>
/// ```
pub fn clear_agent_memory(
    _root_1: &str,
    _dry_run_2: bool,
    _env_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "clearAgentMemory")
}

/// ```typescript
/// memoryInstructions(options: { root: string; dryRun: boolean; file?: AgentFileName } & SuggestOptions): Promise<(InitAgentsResult & { suggestions: Suggestion[]; malformed: number }) | undefined>
/// ```
pub fn memory_instructions(
    _options_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "memoryInstructions")
}

/// ```typescript
/// update(existing)
/// ```
pub fn memory_instructions_update(
    _existing_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "update")
}
