//! Scaffold for `src/ci-gate/options.ts`.

const SOURCE: &str = "src/ci-gate/options.ts";

/// ```typescript
/// gateMode(input: string | undefined): CiGatePolicy["mode"]
/// ```
pub fn gate_mode(_input_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gateMode")
}

/// ```typescript
/// gateThreshold(input: string | undefined): Severity | "none" | undefined
/// ```
pub fn gate_threshold(_input_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gateThreshold")
}

/// ```typescript
/// callback_14_37(severity)
/// ```
pub fn gate_threshold_callback_14_37(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_37")
}

/// ```typescript
/// numberOption(input: string, label: string, max: number): number
/// ```
pub fn number_option(_input_1: &str, _label_2: &str, _max_3: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "numberOption")
}

/// ```typescript
/// baselineOptions(warn: string | undefined, expired: string | undefined)
/// ```
pub fn baseline_options(
    _warn_1: Option<&str>,
    _expired_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "baselineOptions")
}

/// ```typescript
/// callback_25_69(policy)
/// ```
pub fn baseline_options_callback_25_69(
    _policy_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_69")
}

/// ```typescript
/// ciHistoryDepth(depth: string | undefined): number | undefined
/// ```
pub fn ci_history_depth(_depth_1: Option<&str>) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "ciHistoryDepth")
}

/// ```typescript
/// ciLifecycleRules(ended: boolean, within: string | undefined)
/// ```
pub fn ci_lifecycle_rules(
    _ended_1: bool,
    _within_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ciLifecycleRules")
}
