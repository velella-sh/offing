//! Scaffold for `src/policy-replay/scan.ts`.

const SOURCE: &str = "src/policy-replay/scan.ts";

/// ```typescript
/// isFinding(value: unknown): value is CiGateFinding
/// ```
pub fn is_finding(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFinding")
}

/// ```typescript
/// callback_19_25(severity)
/// ```
pub fn is_finding_callback_19_25(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_25")
}

/// ```typescript
/// isReplayEvidence(value: unknown): value is CiGateEvidence
/// ```
pub fn is_replay_evidence(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isReplayEvidence")
}

/// ```typescript
/// callback_39_26(item)
/// ```
pub fn is_replay_evidence_callback_39_26(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_26")
}

/// ```typescript
/// scanChange(setup: ScanSetup)
/// ```
pub fn scan_change(_setup_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanChange")
}

/// ```typescript
/// callback_55_10(pair: ReplayRevisions, provenance: ReplayProvenance, signal: AbortSignal)
/// ```
pub fn scan_change_callback_55_10(
    _pair_1: &serde_json::Value,
    _provenance_2: &serde_json::Value,
    _signal_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_10")
}

/// ```typescript
/// scanSnapshot(setup: ScanSetup, workspace: string, ref: string, provenance: ReplayProvenance, signal: AbortSignal)
/// ```
pub fn scan_snapshot(
    _setup_1: &serde_json::Value,
    _workspace_2: &str,
    _ts_ref_3: &str,
    _provenance_4: &serde_json::Value,
    _signal_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanSnapshot")
}

/// ```typescript
/// replayThresholds(input: readonly string[]): Severity[]
/// ```
pub fn replay_thresholds(_input_1: &[String]) -> crate::StubResult<Vec<crate::types::Severity>> {
    crate::stub(SOURCE, "replayThresholds")
}

/// ```typescript
/// callback_103_32(severity)
/// ```
pub fn replay_thresholds_callback_103_32(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_32")
}
