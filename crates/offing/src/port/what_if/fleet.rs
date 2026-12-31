//! Scaffold for `src/what-if/fleet.ts`.

const SOURCE: &str = "src/what-if/fleet.ts";

/// ```typescript
/// captureReason(report: TargetSimulation): string
/// ```
pub fn capture_reason(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "captureReason")
}

/// ```typescript
/// callback_36_36({ level })
/// ```
pub fn capture_reason_callback_36_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_36")
}

/// ```typescript
/// captureWhatIf(report: RepositorySimulation): FleetWhatIfEvidence
/// ```
pub fn capture_what_if(_report_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "captureWhatIf")
}

/// ```typescript
/// callback_48_33(item)
/// ```
pub fn capture_what_if_callback_48_33(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_33")
}

/// ```typescript
/// evidenceFor(row: z.infer<typeof repository>, target: UpgradeTarget, today: string)
/// ```
pub fn evidence_for(
    _row_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _today_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evidenceFor")
}

/// ```typescript
/// callback_60_5({ runtime, version })
/// ```
pub fn evidence_for_callback_60_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_5")
}

/// ```typescript
/// simulateFleet(record: unknown, targets: readonly UpgradeTarget[], asOf?: string)
/// ```
pub fn simulate_fleet(
    _record_1: &serde_json::Value,
    _targets_2: &[serde_json::Value],
    _as_of_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "simulateFleet")
}

/// ```typescript
/// callback_76_46({ whatIfEvidence })
/// ```
pub fn simulate_fleet_callback_76_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_46")
}

/// ```typescript
/// callback_79_40({ host, name })
/// ```
pub fn simulate_fleet_callback_79_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_40")
}

/// ```typescript
/// callback_83_31(target)
/// ```
pub fn simulate_fleet_callback_83_31(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_31")
}
