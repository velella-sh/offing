//! Scaffold for `src/commands/proof.ts`.

const SOURCE: &str = "src/commands/proof.ts";

/// ```typescript
/// inputs(args: string[])
/// ```
pub fn inputs(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inputs")
}

/// ```typescript
/// run(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "run")
}
