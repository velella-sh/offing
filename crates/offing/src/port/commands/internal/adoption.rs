//! Scaffold for `src/commands/internal/adoption.ts`.

const SOURCE: &str = "src/commands/internal/adoption.ts";

/// ```typescript
/// ciArguments(args: string[])
/// ```
pub fn ci_arguments(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ciArguments")
}

/// ```typescript
/// runCiInstallation(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_ci_installation(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runCiInstallation")
}

/// ```typescript
/// readEvidence(path: string | undefined): Promise<unknown>
/// ```
pub fn read_evidence(_path_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readEvidence")
}

/// ```typescript
/// runSetupProposal(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_setup_proposal(
    _args_1: &[String],
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runSetupProposal")
}
