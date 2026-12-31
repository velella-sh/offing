//! Scaffold for `src/agent-memory/store.ts`.

const SOURCE: &str = "src/agent-memory/store.ts";

/// ```typescript
/// projectRoot(path: string): string
/// ```
pub fn project_root(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "projectRoot")
}

/// ```typescript
/// projectId(root: string): string
/// ```
pub fn project_id(_root_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "projectId")
}

/// ```typescript
/// memoryDirectory(root: string, env: NodeJS.ProcessEnv = process.env): string
/// ```
pub fn memory_directory(
    _root_1: &str,
    _env_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "memoryDirectory")
}

/// ```typescript
/// marker(directory: string): string
/// ```
pub fn marker(_directory_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "marker")
}

/// ```typescript
/// isMemoryEnabled(root: string, env: NodeJS.ProcessEnv = process.env): Promise<boolean>
/// ```
pub fn is_memory_enabled(
    _root_1: &str,
    _env_2: Option<&serde_json::Value>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isMemoryEnabled")
}

/// ```typescript
/// callback_44_5()
/// ```
pub fn is_memory_enabled_callback_44_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_5")
}

/// ```typescript
/// callback_45_5()
/// ```
pub fn is_memory_enabled_callback_45_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_5")
}

/// ```typescript
/// enableMemory(root: string, env: NodeJS.ProcessEnv = process.env): Promise<string>
/// ```
pub fn enable_memory(
    _root_1: &str,
    _env_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "enableMemory")
}

/// ```typescript
/// clearMemory(root: string, env: NodeJS.ProcessEnv = process.env): Promise<boolean>
/// ```
pub fn clear_memory(_root_1: &str, _env_2: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "clearMemory")
}

/// ```typescript
/// parseEvent(text: string): AgentEvent | undefined
/// ```
pub fn parse_event(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseEvent")
}

/// ```typescript
/// retentionMs(env: NodeJS.ProcessEnv): number
/// ```
pub fn retention_ms(_env_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "retentionMs")
}

/// ```typescript
/// load(directory: string, options: StoreOptions): Promise<{ stored: Stored[]; malformed: number }>
/// ```
pub fn load(
    _directory_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "load")
}

/// ```typescript
/// callback_87_45(error: NodeJS.ErrnoException)
/// ```
pub fn load_callback_87_45(_error_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_45")
}

/// ```typescript
/// callback_93_35(entry)
/// ```
pub fn load_callback_93_35(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_35")
}

/// ```typescript
/// callback_95_53()
/// ```
pub fn load_callback_95_53() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_53")
}

/// ```typescript
/// prune(directory: string, options: StoreOptions): Promise<void>
/// ```
pub fn prune(_directory_1: &str, _options_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "prune")
}

/// ```typescript
/// weight({ event }: Stored): number
/// ```
pub fn prune_weight(_binding_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "weight")
}

/// ```typescript
/// callback_110_15(a, b)
/// ```
pub fn prune_callback_110_15(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_15")
}

/// ```typescript
/// callback_111_50({ file })
/// ```
pub fn prune_callback_111_50(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_50")
}

/// ```typescript
/// appendEvent(root: string, event: AgentEvent, options: StoreOptions = {}): Promise<"added" | "duplicate" | "disabled" | "invalid">
/// ```
pub fn append_event(
    _root_1: &str,
    _event_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "appendEvent")
}

/// ```typescript
/// readEvents(root: string, options: StoreOptions = {}): Promise<{ events: AgentEvent[]; malformed: number }>
/// ```
pub fn read_events(
    _root_1: &str,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readEvents")
}

/// ```typescript
/// callback_148_29({ event })
/// ```
pub fn read_events_callback_148_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_29")
}

/// ```typescript
/// callback_149_15(a, b)
/// ```
pub fn read_events_callback_149_15(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_15")
}
