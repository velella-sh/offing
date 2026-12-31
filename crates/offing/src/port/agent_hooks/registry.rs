//! Scaffold for `src/agent-hooks/registry.ts`.

const SOURCE: &str = "src/agent-hooks/registry.ts";

/// ```typescript
/// isHostModule(value: unknown): value is { hostHook: HostHook }
/// ```
pub fn is_host_module(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isHostModule")
}

/// ```typescript
/// loadHostHooks(directory: URL = hostsDirectory): Promise<HostHook[]>
/// ```
pub fn load_host_hooks(
    _directory_1: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "loadHostHooks")
}

/// ```typescript
/// callback_24_51(name)
/// ```
pub fn load_host_hooks_callback_24_51(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_51")
}

/// ```typescript
/// callback_25_32(file)
/// ```
pub fn load_host_hooks_callback_25_32(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_32")
}

/// ```typescript
/// loadHostHook(file: string, directory: URL): Promise<HostHook>
/// ```
pub fn load_host_hook(
    _file_1: &str,
    _directory_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadHostHook")
}

/// ```typescript
/// builtInHostHook(id: string): Promise<HostHook | undefined>
/// ```
pub fn built_in_host_hook(_id_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "builtInHostHook")
}

/// ```typescript
/// builtInHostHooks(): Promise<HostHook[]>
/// ```
pub fn built_in_host_hooks() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "builtInHostHooks")
}
