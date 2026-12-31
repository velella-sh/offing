//! Scaffold for `src/action-io.ts`.

const SOURCE: &str = "src/action-io.ts";

/// ```typescript
/// setOutput(name: string, value: string): Promise<void>
/// ```
pub fn set_output(_name_1: &str, _value_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setOutput")
}

/// ```typescript
/// writeSummary(body: string): Promise<void>
/// ```
pub fn write_summary(_body_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeSummary")
}
