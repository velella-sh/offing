//! Scaffold for `src/commands/upgrade.ts`.

const SOURCE: &str = "src/commands/upgrade.ts";

/// ```typescript
/// openPullRequest(root: string, plan: UpgradePlan, ctx: CommandContext): Promise<number>
/// ```
pub fn open_pull_request(
    _root_1: &str,
    _plan_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "openPullRequest")
}

/// ```typescript
/// callback_23_11(args)
/// ```
pub fn open_pull_request_callback_23_11(
    _args_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_11")
}

/// ```typescript
/// callback_25_31(url)
/// ```
pub fn open_pull_request_callback_25_31(
    _url_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_31")
}

/// ```typescript
/// apply(root: string, plan: UpgradePlan, flags: ReadonlySet<string>, ctx: CommandContext)
/// ```
pub fn apply(
    _root_1: &str,
    _plan_2: &serde_json::Value,
    _flags_3: &serde_json::Value,
    _ctx_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "apply")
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
/// callback_60_39(argument)
/// ```
pub fn run_callback_60_39(_argument_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_39")
}

/// ```typescript
/// callback_61_62(argument)
/// ```
pub fn run_callback_61_62(_argument_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_62")
}

/// ```typescript
/// callback_62_36(flag)
/// ```
pub fn run_callback_62_36(_flag_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_36")
}
