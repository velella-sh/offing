//! Scaffold for `src/what-if/index.ts`.

const SOURCE: &str = "src/what-if/index.ts";

/// ```typescript
/// supportVerdict(upgrade: UpgradeReport, support: Awaited<ReturnType<typeof targetSupport>>): UpgradeReport["verdict"]
/// ```
pub fn support_verdict(
    _upgrade_1: &serde_json::Value,
    _support_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "supportVerdict")
}

/// ```typescript
/// callback_33_59(id)
/// ```
pub fn support_verdict_callback_33_59(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_59")
}

/// ```typescript
/// callback_34_59({ level })
/// ```
pub fn support_verdict_callback_34_59(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_59")
}

/// ```typescript
/// prepare(scan: ScanResult, months: number, effort: boolean)
/// ```
pub fn prepare(
    _scan_1: &crate::types::ScanResult,
    _months_2: f64,
    _effort_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepare")
}

/// ```typescript
/// callback_44_77(rule)
/// ```
pub fn prepare_callback_44_77(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_77")
}

/// ```typescript
/// summarize(inputs: Awaited<ReturnType<typeof prepare>>, target: UpgradeTarget)
/// ```
pub fn summarize(
    _inputs_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "summarize")
}

/// ```typescript
/// callback_67_26({ evidence })
/// ```
pub fn summarize_callback_67_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_26")
}

/// ```typescript
/// callback_80_17(item)
/// ```
pub fn summarize_callback_80_17(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_17")
}

/// ```typescript
/// callback_85_13({ subject })
/// ```
pub fn summarize_callback_85_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_13")
}

/// ```typescript
/// callback_86_10(issue)
/// ```
pub fn summarize_callback_86_10(
    _issue_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_10")
}

/// ```typescript
/// dateAndHorizon(options: Options): { today: string; months: number }
/// ```
pub fn date_and_horizon(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dateAndHorizon")
}

/// ```typescript
/// simulateScan(scan: ScanResult, targets: readonly UpgradeTarget[], options: Options = {})
/// ```
pub fn simulate_scan(
    _scan_1: &crate::types::ScanResult,
    _targets_2: &[serde_json::Value],
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "simulateScan")
}

/// ```typescript
/// simulateRepository(path: string, targets: readonly UpgradeTarget[], options: Options = {})
/// ```
pub fn simulate_repository(
    _path_1: &str,
    _targets_2: &[serde_json::Value],
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "simulateRepository")
}
