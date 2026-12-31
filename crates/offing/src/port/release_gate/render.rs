//! Scaffold for `src/release-gate/render.ts`.

const SOURCE: &str = "src/release-gate/render.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// timing(reason: GateReason): string
/// ```
pub fn timing(_reason_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "timing")
}

/// ```typescript
/// reasonText(reason: GateReason): string
/// ```
pub fn reason_text(_reason_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reasonText")
}

/// ```typescript
/// renderDecision(decision: GateDecision): string
/// ```
pub fn render_decision(_decision_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDecision")
}

/// ```typescript
/// callback_30_29(reason)
/// ```
pub fn render_decision_callback_30_29(
    _reason_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_29")
}

/// ```typescript
/// gateFinding(reason: GateReason, root: string, index: number): Finding
/// ```
pub fn gate_finding(
    _reason_1: &serde_json::Value,
    _root_2: &str,
    _index_3: f64,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "gateFinding")
}

/// ```typescript
/// callback_48_71(url)
/// ```
pub fn gate_finding_callback_48_71(
    _url_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_71")
}

/// ```typescript
/// renderGateSarif(report: GateReport): string
/// ```
pub fn render_gate_sarif(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderGateSarif")
}

/// ```typescript
/// callback_58_44({ input, reasons })
/// ```
pub fn render_gate_sarif_callback_58_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_44")
}

/// ```typescript
/// callback_59_17(reason, index)
/// ```
pub fn render_gate_sarif_callback_58_44_callback_59_17(
    _reason_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_17")
}

/// ```typescript
/// callback_70_31({ finding })
/// ```
pub fn render_gate_sarif_callback_70_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_31")
}

/// ```typescript
/// callback_77_34({ excepted })
/// ```
pub fn render_gate_sarif_callback_77_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_34")
}

/// ```typescript
/// callback_77_66({ finding })
/// ```
pub fn render_gate_sarif_callback_77_66(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_66")
}

/// ```typescript
/// callback_83_48({ reasons })
/// ```
pub fn render_gate_sarif_callback_83_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_48")
}

/// ```typescript
/// callback_84_21({ prediction })
/// ```
pub fn render_gate_sarif_callback_83_48_callback_84_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_21")
}

/// ```typescript
/// renderGate(report: GateReport, format: "text" | "json" | "sarif"): string
/// ```
pub fn render_gate(_report_1: &serde_json::Value, _format_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderGate")
}
