//! Scaffold for `src/ci-gate/render.ts`.

const SOURCE: &str = "src/ci-gate/render.ts";

/// ```typescript
/// renderCiSummary(decision: CiGateDecision): string
/// ```
pub fn render_ci_summary(_decision_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCiSummary")
}

/// ```typescript
/// renderCiDecision(decision: CiGateDecision): string
/// ```
pub fn render_ci_decision(_decision_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCiDecision")
}

/// ```typescript
/// writeCiReport(path: string, content: string): Promise<string>
/// ```
pub fn write_ci_report(_path_1: &str, _content_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "writeCiReport")
}

/// ```typescript
/// writeCiCodeQuality(path: string, result: GateResult): Promise<void>
/// ```
pub fn write_ci_code_quality(
    _path_1: &str,
    _result_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeCiCodeQuality")
}
