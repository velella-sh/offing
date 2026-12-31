//! Scaffold for `src/ci-gate/evaluate.ts`.

const SOURCE: &str = "src/ci-gate/evaluate.ts";

/// ```typescript
/// meetsSeverity(severity: Severity, threshold: Severity): boolean
/// ```
pub fn meets_severity(
    _severity_1: &crate::types::Severity,
    _threshold_2: &crate::types::Severity,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "meetsSeverity")
}

/// ```typescript
/// evaluate(evidence: CiGateEvidence, policy: CiGatePolicy, enforceThreshold: Severity | "none"): { status: CiGateStatus; reason: string }
/// ```
pub fn evaluate(
    _evidence_1: &serde_json::Value,
    _policy_2: &serde_json::Value,
    _enforce_threshold_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluate")
}

/// ```typescript
/// callback_17_32({ eligible, severity })
/// ```
pub fn evaluate_callback_17_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_17_32")
}

/// ```typescript
/// callback_26_18({ eligible, severity })
/// ```
pub fn evaluate_callback_26_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_18")
}

/// ```typescript
/// evaluateCiDecision(evidence: CiGateEvidence | { unavailable: "inconclusive" | "error"; reason: string }, policy: CiGatePolicy, enforceThreshold: Severity | "none", context?: CiGateContext): CiGateDecision
/// ```
pub fn evaluate_ci_decision(
    _evidence_1: &serde_json::Value,
    _policy_2: &serde_json::Value,
    _enforce_threshold_3: &serde_json::Value,
    _context_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateCiDecision")
}

/// ```typescript
/// callback_52_51({ id })
/// ```
pub fn evaluate_ci_decision_callback_52_51(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_51")
}

/// ```typescript
/// callback_53_47({ id })
/// ```
pub fn evaluate_ci_decision_callback_53_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_47")
}
