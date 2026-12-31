//! Scaffold for `src/init-hooks.ts`.

const SOURCE: &str = "src/init-hooks.ts";

/// ```typescript
/// hookBlock(gate: Severity, chain = false): string
/// ```
pub fn hook_block(
    _gate_1: &crate::types::Severity,
    _chain_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "hookBlock")
}

/// ```typescript
/// withHookBlock(existing: string | undefined, gate: Severity, chain = false): { text: string; change: "created" | "added" | "updated" | "unchanged" }
/// ```
pub fn with_hook_block(
    _existing_1: Option<&str>,
    _gate_2: &crate::types::Severity,
    _chain_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withHookBlock")
}

/// ```typescript
/// read(path: string): Promise<string | undefined>
/// ```
pub fn read(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// exists(path: string)
/// ```
pub fn exists(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// callback_95_5()
/// ```
pub fn exists_callback_95_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_5")
}

/// ```typescript
/// callback_96_5()
/// ```
pub fn exists_callback_96_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_5")
}

/// ```typescript
/// initHooks(options: InitHooksOptions): Promise<InitHooksResult>
/// ```
pub fn init_hooks(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initHooks")
}

/// ```typescript
/// callback_102_40()
/// ```
pub fn init_hooks_callback_102_40() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_40")
}

/// ```typescript
/// detectedHookHosts(hosts: readonly HostHook[], root: string, env: NodeJS.ProcessEnv = process.env, home = homedir()): Promise<HostHook[]>
/// ```
pub fn detected_hook_hosts(
    _hosts_1: &[serde_json::Value],
    _root_2: &str,
    _env_3: Option<&serde_json::Value>,
    _home_4: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "detectedHookHosts")
}

/// ```typescript
/// callback_149_46(host)
/// ```
pub fn detected_hook_hosts_callback_149_46(
    _host_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_46")
}

/// ```typescript
/// callback_150_23(_, index)
/// ```
pub fn detected_hook_hosts_callback_150_23(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_23")
}

/// ```typescript
/// detectHookHost(host: HostHook, root: string, env: NodeJS.ProcessEnv, home: string): Promise<boolean>
/// ```
pub fn detect_hook_host(
    _host_1: &serde_json::Value,
    _root_2: &str,
    _env_3: &serde_json::Value,
    _home_4: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "detectHookHost")
}

/// ```typescript
/// callback_154_40(marker)
/// ```
pub fn detect_hook_host_callback_154_40(
    _marker_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_40")
}

/// ```typescript
/// callback_159_42(name)
/// ```
pub fn detect_hook_host_callback_159_42(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_42")
}

/// ```typescript
/// callback_159_67(extension)
/// ```
pub fn detect_hook_host_callback_159_42_callback_159_67(
    _extension_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_67")
}

/// ```typescript
/// callback_162_25(directory)
/// ```
pub fn detect_hook_host_callback_162_25(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_25")
}

/// ```typescript
/// callback_163_20(binary)
/// ```
pub fn detect_hook_host_callback_162_25_callback_163_20(
    _binary_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_20")
}

/// ```typescript
/// callback_165_11()
/// ```
pub fn detect_hook_host_callback_162_25_callback_163_20_callback_165_11()
-> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_11")
}

/// ```typescript
/// callback_166_11()
/// ```
pub fn detect_hook_host_callback_162_25_callback_163_20_callback_166_11()
-> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_11")
}
