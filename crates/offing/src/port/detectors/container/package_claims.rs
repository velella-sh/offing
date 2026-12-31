//! Scaffold for `src/detectors/container/package-claims.ts`.

const SOURCE: &str = "src/detectors/container/package-claims.ts";

/// ```typescript
/// architecture(value: string): string
/// ```
pub fn architecture(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "architecture")
}

/// ```typescript
/// architectureDiffers(claimed: string | undefined, installed: string | undefined): boolean
/// ```
pub fn architecture_differs(
    _claimed_1: Option<&str>,
    _installed_2: Option<&str>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "architectureDiffers")
}

/// ```typescript
/// applies(claim: SupportClaim, facts: PackageFacts): boolean
/// ```
pub fn applies(
    _claim_1: &serde_json::Value,
    _facts_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// latest(claims: readonly SupportClaim[]): string | undefined
/// ```
pub fn latest(_claims_1: &[serde_json::Value]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "latest")
}

/// ```typescript
/// callback_52_14({ effectiveTo })
/// ```
pub fn latest_callback_52_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_14")
}

/// ```typescript
/// paidSupport(claims: readonly SupportClaim[]): PaidSupport[]
/// ```
pub fn paid_support(_claims_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "paidSupport")
}

/// ```typescript
/// callback_57_25({ layer, status, scope, effectiveTo })
/// ```
pub fn paid_support_callback_57_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_25")
}

/// ```typescript
/// packageClaimVerdict(claims: readonly SupportClaim[], facts: PackageFacts): Omit<DetectorFinding, "id" | "location"> | null | undefined
/// ```
pub fn package_claim_verdict(
    _claims_1: &[serde_json::Value],
    _facts_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageClaimVerdict")
}

/// ```typescript
/// callback_80_34(claim)
/// ```
pub fn package_claim_verdict_callback_80_34(
    _claim_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_34")
}

/// ```typescript
/// callback_80_73(a, b)
/// ```
pub fn package_claim_verdict_callback_80_73(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_73")
}

/// ```typescript
/// callback_81_40({ layer })
/// ```
pub fn package_claim_verdict_callback_81_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_40")
}

/// ```typescript
/// callback_82_37({ status })
/// ```
pub fn package_claim_verdict_callback_82_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_37")
}

/// ```typescript
/// callback_88_16({ effectiveFrom })
/// ```
pub fn package_claim_verdict_callback_88_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_16")
}

/// ```typescript
/// callback_90_44({ status })
/// ```
pub fn package_claim_verdict_callback_90_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_44")
}

/// ```typescript
/// callback_101_51(claim)
/// ```
pub fn package_claim_verdict_callback_101_51(
    _claim_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_51")
}

/// ```typescript
/// callback_108_31(claim)
/// ```
pub fn package_claim_verdict_callback_108_31(
    _claim_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_31")
}
