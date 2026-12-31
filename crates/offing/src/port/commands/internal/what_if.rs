//! Scaffold for `src/commands/internal/what-if.ts`.

const SOURCE: &str = "src/commands/internal/what-if.ts";

/// ```typescript
/// parse(args: string[])
/// ```
pub fn parse(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// formatOf(values: Flags): WhatIfFormat
/// ```
pub fn format_of(_values_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "formatOf")
}

/// ```typescript
/// simulationDate(values: Flags): string | undefined
/// ```
pub fn simulation_date(_values_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "simulationDate")
}

/// ```typescript
/// loadReport(values: Flags, positionals: string[])
/// ```
pub fn load_report(
    _values_1: &serde_json::Value,
    _positionals_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadReport")
}

/// ```typescript
/// runWhatIf(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run_what_if(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runWhatIf")
}
