//! Scaffold for `src/plan-upgrade.ts`.

const SOURCE: &str = "src/plan-upgrade.ts";

/// ```typescript
/// full(version: string): string
/// ```
pub fn full(_version_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "full")
}

/// ```typescript
/// compareIn(runtime: string)
/// ```
pub fn compare_in(_runtime_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareIn")
}

/// ```typescript
/// callback_25_10(left: string, right: string)
/// ```
pub fn compare_in_callback_25_10(
    _left_1: &str,
    _right_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_10")
}

/// ```typescript
/// lowestPin(pins: readonly RuntimePin[], { runtime, parts }: Runtime)
/// ```
pub fn lowest_pin(
    _pins_1: &[serde_json::Value],
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lowestPin")
}

/// ```typescript
/// callback_32_13(entry)
/// ```
pub fn lowest_pin_callback_32_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_13")
}

/// ```typescript
/// callback_33_10(entry)
/// ```
pub fn lowest_pin_callback_33_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_10")
}

/// ```typescript
/// callback_34_13({ version })
/// ```
pub fn lowest_pin_callback_34_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_13")
}

/// ```typescript
/// callback_35_11(left, right)
/// ```
pub fn lowest_pin_callback_35_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_11")
}

/// ```typescript
/// route(purl: string, current: string, versions: readonly string[], asOf: string)
/// ```
pub fn route(
    _purl_1: &str,
    _current_2: &str,
    _versions_3: &[String],
    _as_of_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "route")
}

/// ```typescript
/// callback_53_46(step)
/// ```
pub fn route_callback_53_46(_step_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_46")
}

/// ```typescript
/// callback_53_68({ version })
/// ```
pub fn route_callback_53_46_callback_53_68(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_68")
}

/// ```typescript
/// sourceUrls(registry: string, ruleIds: readonly string[]): Promise<string[]>
/// ```
pub fn source_urls(_registry_1: &str, _rule_ids_2: &[String]) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "sourceUrls")
}

/// ```typescript
/// callback_65_35(id)
/// ```
pub fn source_urls_callback_65_35(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_35")
}

/// ```typescript
/// callback_65_54(rule)
/// ```
pub fn source_urls_callback_65_35_callback_65_54(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_54")
}

/// ```typescript
/// callback_66_34({ url })
/// ```
pub fn source_urls_callback_66_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_34")
}

/// ```typescript
/// upgradeFor(entry: Runtime, pins: readonly RuntimePin[], asOf: string): Promise<PlanUpgrade | undefined>
/// ```
pub fn upgrade_for(
    _entry_1: &serde_json::Value,
    _pins_2: &[serde_json::Value],
    _as_of_3: &str,
) -> crate::StubResult<Option<crate::types::PlanUpgrade>> {
    crate::stub(SOURCE, "upgradeFor")
}

/// ```typescript
/// callback_74_26({ line })
/// ```
pub fn upgrade_for_callback_74_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_26")
}

/// ```typescript
/// callback_80_34({ start }: Line)
/// ```
pub fn upgrade_for_callback_80_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_34")
}

/// ```typescript
/// callback_81_31({ line })
/// ```
pub fn upgrade_for_callback_81_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_31")
}

/// ```typescript
/// callback_81_64(version)
/// ```
pub fn upgrade_for_callback_81_64(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_64")
}

/// ```typescript
/// callback_88_34({ line })
/// ```
pub fn upgrade_for_callback_88_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_34")
}

/// ```typescript
/// callback_88_75({ ruleId })
/// ```
pub fn upgrade_for_callback_88_75(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_75")
}

/// ```typescript
/// planUpgrades(pins: readonly RuntimePin[], asOf: string): Promise<PlanUpgrade[]>
/// ```
pub fn plan_upgrades(
    _pins_1: &[serde_json::Value],
    _as_of_2: &str,
) -> crate::StubResult<Vec<crate::types::PlanUpgrade>> {
    crate::stub(SOURCE, "planUpgrades")
}

/// ```typescript
/// callback_108_51(entry)
/// ```
pub fn plan_upgrades_callback_108_51(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_51")
}

/// ```typescript
/// callback_109_26(upgrade): upgrade is PlanUpgrade
/// ```
pub fn plan_upgrades_callback_109_26(_upgrade_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_109_26")
}
