//! Scaffold for `src/commands/watch.ts`.

const SOURCE: &str = "src/commands/watch.ts";

/// ```typescript
/// usage(): string
/// ```
pub fn usage() -> crate::StubResult<String> {
    crate::stub(SOURCE, "usage")
}

/// ```typescript
/// reportOrRethrow(error: unknown, ctx: CommandContext): number
/// ```
pub fn report_or_rethrow(
    _error_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "reportOrRethrow")
}

/// ```typescript
/// registerWatched(subcommand: "add" | "remove", operands: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn register_watched(
    _subcommand_1: &str,
    _operands_2: &[String],
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "registerWatched")
}

/// ```typescript
/// listProjects(operands: string[], json: boolean, ctx: CommandContext): Promise<number>
/// ```
pub fn list_projects(
    _operands_1: &[String],
    _json_2: bool,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "listProjects")
}

/// ```typescript
/// runDigest(operands: string[], json: boolean, ctx: CommandContext): Promise<number>
/// ```
pub fn run_digest(
    _operands_1: &[String],
    _json_2: bool,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runDigest")
}

/// ```typescript
/// callback_58_21(argument)
/// ```
pub fn run_digest_callback_58_21(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_21")
}

/// ```typescript
/// runBoard(json: boolean): Promise<number>
/// ```
pub fn run_board(_json_1: bool) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runBoard")
}

/// ```typescript
/// callback_76_13(operands, _json, ctx)
/// ```
pub fn callback_76_13(
    _operands_1: &serde_json::Value,
    _json_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_13")
}

/// ```typescript
/// callback_77_16(operands, _json, ctx)
/// ```
pub fn callback_77_16(
    _operands_1: &serde_json::Value,
    _json_2: &serde_json::Value,
    _ctx_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_16")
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
/// callback_96_43(state)
/// ```
pub fn run_callback_96_43(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_43")
}

/// ```typescript
/// callback_98_9(argument, index)
/// ```
pub fn run_callback_96_43_callback_98_9(
    _argument_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_9")
}

/// ```typescript
/// callback_103_38(argument)
/// ```
pub fn run_callback_96_43_callback_103_38(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_38")
}
