//! Scaffold for `src/forecast-tool.ts`.

const SOURCE: &str = "src/forecast-tool.ts";

/// ```typescript
/// run(input: ForecastToolInput, context: ForecastToolContext): Promise<ForecastToolResult>
/// ```
pub fn run(
    _input_1: &serde_json::Value,
    _context_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

pub mod data;

pub mod parse_lock;

pub mod parse_python;

pub mod parse_workflow;

pub mod predictions;

pub mod records;

pub mod references;

pub mod remote;

pub mod report;
