//! Scaffold for `src/fleet-policy/compliance.ts`.

const SOURCE: &str = "src/fleet-policy/compliance.ts";

/// ```typescript
/// hash(value: string): string
/// ```
pub fn hash(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "hash")
}

/// ```typescript
/// fleetPolicyCompliance(report: ScanResult, options: FleetPolicyOptions & { reference: string }): Promise<FleetPolicyCompliance>
/// ```
pub fn fleet_policy_compliance(
    _report_1: &crate::types::ScanResult,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetPolicyCompliance")
}
