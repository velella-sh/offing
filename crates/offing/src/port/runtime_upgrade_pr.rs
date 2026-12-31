//! Scaffold for `src/runtime-upgrade-pr.ts`.

const SOURCE: &str = "src/runtime-upgrade-pr.ts";

/// ```typescript
/// upgradeCheckout(root: string, repository: string, runtime: UpgradeRuntime, access: RescueAccess): Promise<RescueOutcome>
/// ```
pub fn upgrade_checkout(
    _root_1: &str,
    _repository_2: &str,
    _runtime_3: &serde_json::Value,
    _access_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "upgradeCheckout")
}

/// ```typescript
/// plan(result)
/// ```
pub fn upgrade_checkout_plan(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}
