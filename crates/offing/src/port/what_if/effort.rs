//! Scaffold for `src/what-if/effort.ts`.

const SOURCE: &str = "src/what-if/effort.ts";

/// ```typescript
/// assisted(finding: Finding | undefined, fallback: string): Effort
/// ```
pub fn assisted(
    _finding_1: Option<&crate::types::Finding>,
    _fallback_2: &str,
) -> crate::StubResult<crate::types::Effort> {
    crate::stub(SOURCE, "assisted")
}

/// ```typescript
/// automaticPin(scan: ScanResult, pin: Pin, target: UpgradeTarget, finding: Finding): Promise<boolean>
/// ```
pub fn automatic_pin(
    _scan_1: &crate::types::ScanResult,
    _pin_2: &serde_json::Value,
    _target_3: &serde_json::Value,
    _finding_4: &crate::types::Finding,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "automaticPin")
}

/// ```typescript
/// callback_44_81()
/// ```
pub fn automatic_pin_callback_44_81() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_81")
}

/// ```typescript
/// callback_47_35(patch)
/// ```
pub fn automatic_pin_callback_47_35(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_35")
}

/// ```typescript
/// pinEffort(scan: ScanResult, pin: Pin, target: UpgradeTarget): Promise<Effort>
/// ```
pub fn pin_effort(
    _scan_1: &crate::types::ScanResult,
    _pin_2: &serde_json::Value,
    _target_3: &serde_json::Value,
) -> crate::StubResult<crate::types::Effort> {
    crate::stub(SOURCE, "pinEffort")
}

/// ```typescript
/// callback_70_19({ migration })
/// ```
pub fn pin_effort_callback_70_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_19")
}

/// ```typescript
/// issueEffort(scan: ScanResult, issue: UpgradeIssue): Effort
/// ```
pub fn issue_effort(
    _scan_1: &crate::types::ScanResult,
    _issue_2: &serde_json::Value,
) -> crate::StubResult<crate::types::Effort> {
    crate::stub(SOURCE, "issueEffort")
}

/// ```typescript
/// callback_77_5({ ruleId, location })
/// ```
pub fn issue_effort_callback_77_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_5")
}
