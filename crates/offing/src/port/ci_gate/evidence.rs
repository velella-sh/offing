//! Scaffold for `src/ci-gate/evidence.ts`.

const SOURCE: &str = "src/ci-gate/evidence.ts";

/// ```typescript
/// collectCiEvidence(base: ScanResult, head: ScanResult, setup: CiGateConfiguration): Promise<CiGateEvidence>
/// ```
pub fn collect_ci_evidence(
    _base_1: &crate::types::ScanResult,
    _head_2: &crate::types::ScanResult,
    _setup_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectCiEvidence")
}

/// ```typescript
/// evaluateCiEvidence(base: ScanResult, head: ScanResult, setup: CiGateConfiguration, planFixes = false)
/// ```
pub fn evaluate_ci_evidence(
    _base_1: &crate::types::ScanResult,
    _head_2: &crate::types::ScanResult,
    _setup_3: &serde_json::Value,
    _plan_fixes_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateCiEvidence")
}

/// ```typescript
/// describe(finding: Finding): CiGateFinding
/// ```
pub fn evaluate_ci_evidence_describe(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "describe")
}

/// ```typescript
/// callback_65_48({ id })
/// ```
pub fn evaluate_ci_evidence_callback_65_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_48")
}

/// ```typescript
/// callback_68_37(finding)
/// ```
pub fn evaluate_ci_evidence_callback_68_37(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_37")
}

/// ```typescript
/// callback_74_31(violation)
/// ```
pub fn evaluate_ci_evidence_callback_74_31(
    _violation_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_31")
}

/// ```typescript
/// excepted(finding: Finding, setup: CiGateConfiguration): boolean
/// ```
pub fn excepted(
    _finding_1: &crate::types::Finding,
    _setup_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "excepted")
}

/// ```typescript
/// fixableFindings(result: ScanResult): Promise<Set<Finding>>
/// ```
pub fn fixable_findings(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fixableFindings")
}

/// ```typescript
/// callback_96_37({ path })
/// ```
pub fn fixable_findings_callback_96_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_37")
}

/// ```typescript
/// callback_99_37(fixer)
/// ```
pub fn fixable_findings_callback_99_37(
    _fixer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_37")
}
