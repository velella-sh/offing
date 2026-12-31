//! Scaffold for `src/instruction-audit/report.ts`.

const SOURCE: &str = "src/instruction-audit/report.ts";

/// ```typescript
/// inline(value: string): string
/// ```
pub fn inline(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "inline")
}

/// ```typescript
/// callback_27_35(character)
/// ```
pub fn inline_callback_27_35(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_35")
}

/// ```typescript
/// evidenceLine(item: InstructionEvidence): string
/// ```
pub fn evidence_line(_item_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "evidenceLine")
}

/// ```typescript
/// renderInstructionAudit(report: InstructionReport, json: boolean): string
/// ```
pub fn render_instruction_audit(
    _report_1: &serde_json::Value,
    _json_2: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderInstructionAudit")
}

/// ```typescript
/// callback_48_43({ status })
/// ```
pub fn render_instruction_audit_callback_48_43(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_43")
}

/// ```typescript
/// callback_55_26({ path, reason })
/// ```
pub fn render_instruction_audit_callback_55_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_26")
}
