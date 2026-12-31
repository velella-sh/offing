//! Scaffold for `src/domain.ts`.

const SOURCE: &str = "src/domain.ts";

/// ```typescript
/// riskScore(finding: Pick<Finding, "deadline" | "usages" | "impact">, today: string, advisories = 0): RiskScore
/// ```
pub fn risk_score(
    _finding_1: &serde_json::Value,
    _today_2: &str,
    _advisories_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::RiskScore> {
    crate::stub(SOURCE, "riskScore")
}

/// ```typescript
/// isPulledIn({ dependencyPath }: { dependencyPath?: string[] }): boolean
/// ```
pub fn is_pulled_in(_binding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPulledIn")
}

/// ```typescript
/// callback_371_50(call)
/// ```
pub fn is_pulled_in_callback_371_50(
    _call_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_371_50")
}
