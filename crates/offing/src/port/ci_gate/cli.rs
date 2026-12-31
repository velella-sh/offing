//! Scaffold for `src/ci-gate/cli.ts`.

const SOURCE: &str = "src/ci-gate/cli.ts";

/// ```typescript
/// providerEvent(provider: string | undefined): EventRefs
/// ```
pub fn provider_event(_provider_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "providerEvent")
}

/// ```typescript
/// parseCiCli(args: string[])
/// ```
pub fn parse_ci_cli(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCiCli")
}

/// ```typescript
/// runCiCli(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_ci_cli(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runCiCli")
}
