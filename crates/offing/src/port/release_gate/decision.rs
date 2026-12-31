//! Scaffold for `src/release-gate/decision.ts`.

const SOURCE: &str = "src/release-gate/decision.ts";

/// ```typescript
/// parseGateDays(value: string): number
/// ```
pub fn parse_gate_days(_value_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "parseGateDays")
}

/// ```typescript
/// gateWindow(asOf: string, withinDays = DEFAULT_WITHIN_DAYS, supportUntil?: string, noData: string = "warn"): GateWindow
/// ```
pub fn gate_window(
    _as_of_1: &str,
    _within_days_2: Option<&serde_json::Value>,
    _support_until_3: Option<&str>,
    _no_data_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gateWindow")
}

/// ```typescript
/// reasonFor(observation: LifecycleObservation, window: GateWindow, exceptions: readonly PolicyException[]): GateReason[]
/// ```
pub fn reason_for(
    _observation_1: &serde_json::Value,
    _window_2: &serde_json::Value,
    _exceptions_3: &[crate::types::PolicyException],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "reasonFor")
}

/// ```typescript
/// decideRelease(input: GateInput, observations: readonly LifecycleObservation[], window: GateWindow, exceptions: readonly PolicyException[] = []): GateDecision
/// ```
pub fn decide_release(
    _input_1: &serde_json::Value,
    _observations_2: &[serde_json::Value],
    _window_3: &serde_json::Value,
    _exceptions_4: Option<&[crate::types::PolicyException]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decideRelease")
}

/// ```typescript
/// callback_132_40(observation)
/// ```
pub fn decide_release_callback_132_40(
    _observation_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_40")
}

/// ```typescript
/// callback_133_32({ outcome })
/// ```
pub fn decide_release_callback_133_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_32")
}

/// ```typescript
/// callback_135_20({ outcome })
/// ```
pub fn decide_release_callback_135_20(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_20")
}

/// ```typescript
/// gateReport(window: GateWindow, decisions: GateDecision[], releaseRef?: string): GateReport
/// ```
pub fn gate_report(
    _window_1: &serde_json::Value,
    _decisions_2: &[serde_json::Value],
    _release_ref_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gateReport")
}
