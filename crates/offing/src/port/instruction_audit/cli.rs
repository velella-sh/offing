//! Scaffold for `src/instruction-audit/cli.ts`.

const SOURCE: &str = "src/instruction-audit/cli.ts";

/// ```typescript
/// runInstructionAudit(args: string[]): Promise<number>
/// ```
pub fn run_instruction_audit(_args_1: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "runInstructionAudit")
}

/// ```typescript
/// callback_27_28({ status })
/// ```
pub fn run_instruction_audit_callback_27_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_28")
}

/// ```typescript
/// callback_28_26({ reason })
/// ```
pub fn run_instruction_audit_callback_28_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_26")
}
