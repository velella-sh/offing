//! Scaffold for `src/actions-lockfile/scan-cli.ts`.

const SOURCE: &str = "src/actions-lockfile/scan-cli.ts";

/// ```typescript
/// runActionLocksCli(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_action_locks_cli(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runActionLocksCli")
}
