//! Scaffold for `src/commands/data.ts`.

const SOURCE: &str = "src/commands/data.ts";

/// ```typescript
/// updatePinnedData(version: string | undefined, options: Omit<DataUpdateOptions, "version"> = {})
/// ```
pub fn update_pinned_data(
    _version_1: Option<&str>,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "updatePinnedData")
}

/// ```typescript
/// relaunchWithEnvironmentProxy(): number | undefined
/// ```
pub fn relaunch_with_environment_proxy() -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "relaunchWithEnvironmentProxy")
}

/// ```typescript
/// callback_24_83(name)
/// ```
pub fn relaunch_with_environment_proxy_callback_24_83(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_83")
}

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_48_42(state)
/// ```
pub fn run_callback_48_42(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_42")
}
