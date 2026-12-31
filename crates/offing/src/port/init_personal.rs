//! Scaffold for `src/init-personal.ts`.

const SOURCE: &str = "src/init-personal.ts";

/// ```typescript
/// read(path: string): Promise<string | undefined>
/// ```
pub fn read(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// globalHooksPath(env: NodeJS.ProcessEnv): Promise<string | undefined>
/// ```
pub fn global_hooks_path(_env_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "globalHooksPath")
}

/// ```typescript
/// personalDirectory(env: NodeJS.ProcessEnv): string
/// ```
pub fn personal_directory(_env_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "personalDirectory")
}

/// ```typescript
/// hasPersonalConfig(env: NodeJS.ProcessEnv = process.env): Promise<boolean>
/// ```
pub fn has_personal_config(_env_1: Option<&serde_json::Value>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasPersonalConfig")
}

/// ```typescript
/// personalPaths(env: NodeJS.ProcessEnv): PersonalPaths
/// ```
pub fn personal_paths(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "personalPaths")
}

/// ```typescript
/// assertHooksPathFree(current: string | undefined, paths: PersonalPaths, gate: Severity): void
/// ```
pub fn assert_hooks_path_free(
    _current_1: Option<&str>,
    _paths_2: &serde_json::Value,
    _gate_3: &crate::types::Severity,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertHooksPathFree")
}

/// ```typescript
/// assertHookManaged(hook: ReturnType<typeof withHookBlock>, hookFile: string): void
/// ```
pub fn assert_hook_managed(
    _hook_1: &serde_json::Value,
    _hook_file_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertHookManaged")
}

/// ```typescript
/// personalDiff(paths: PersonalPaths, hook: ReturnType<typeof withHookBlock>, hookBefore: string | undefined, configBefore: string | undefined, config: string): string
/// ```
pub fn personal_diff(
    _paths_1: &serde_json::Value,
    _hook_2: &serde_json::Value,
    _hook_before_3: Option<&str>,
    _config_before_4: Option<&str>,
    _config_5: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "personalDiff")
}

/// ```typescript
/// personalChange(unchanged: boolean, hookBefore: string | undefined): InitPersonalResult["change"]
/// ```
pub fn personal_change(
    _unchanged_1: bool,
    _hook_before_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "personalChange")
}

/// ```typescript
/// writePersonal(write: PersonalWrite, env: NodeJS.ProcessEnv, confirm: InitPersonalOptions["confirm"]): Promise<boolean>
/// ```
pub fn write_personal(
    _write_1: &serde_json::Value,
    _env_2: &serde_json::Value,
    _confirm_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "writePersonal")
}

/// ```typescript
/// initPersonal(options: InitPersonalOptions): Promise<InitPersonalResult>
/// ```
pub fn init_personal(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "initPersonal")
}
