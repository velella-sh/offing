//! Scaffold for `src/ci-gate/index.ts`.

const SOURCE: &str = "src/ci-gate/index.ts";

/// ```typescript
/// ciPolicy(mode: CiGatePolicy["mode"], threshold: Severity | "none"): CiGatePolicy
/// ```
pub fn ci_policy(
    _mode_1: &serde_json::Value,
    _threshold_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ciPolicy")
}

/// ```typescript
/// eventScope({ event, base, head, fullScan }: GateOptions, range: Range): NonNullable<CiGateDecision["event"]>
/// ```
pub fn event_scope(
    _binding_1: &serde_json::Value,
    _range_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "eventScope")
}

/// ```typescript
/// mergeCoverage(base: ScanResult, head: ScanResult): NonNullable<CiGateDecision["coverage"]>
/// ```
pub fn merge_coverage(
    _base_1: &crate::types::ScanResult,
    _head_2: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeCoverage")
}

/// ```typescript
/// values(field: "ecosystems" | "filesRead" | "unsupportedFiles")
/// ```
pub fn merge_coverage_values(_field_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "values")
}

/// ```typescript
/// missingCoverage(base: ScanResult, head: ScanResult, coverage: NonNullable<CiGateDecision["coverage"]>): Unavailable | undefined
/// ```
pub fn missing_coverage(
    _base_1: &crate::types::ScanResult,
    _head_2: &crate::types::ScanResult,
    _coverage_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "missingCoverage")
}

/// ```typescript
/// failedCiGate(options: GateOptions, reason: string, detail?: string): GateResult
/// ```
pub fn failed_ci_gate(
    _options_1: &serde_json::Value,
    _reason_2: &str,
    _detail_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "failedCiGate")
}

/// ```typescript
/// resolveScope(root: string, options: GateOptions)
/// ```
pub fn resolve_scope(
    _root_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveScope")
}

/// ```typescript
/// missingEvidence(options: GateOptions, range: Range, scan: RangeScan): Unavailable | undefined
/// ```
pub fn missing_evidence(
    _options_1: &serde_json::Value,
    _range_2: &serde_json::Value,
    _scan_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "missingEvidence")
}

/// ```typescript
/// incrementalEvidence(range: Range, scan: RangeScan, fallback: string | undefined): Omit<Incremental, "durationMs">
/// ```
pub fn incremental_evidence(
    _range_1: &serde_json::Value,
    _scan_2: &serde_json::Value,
    _fallback_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "incrementalEvidence")
}

/// ```typescript
/// scanRange(options: GateOptions, range: Extract<Range, { kind: "range" | "full" }>, today: string)
/// ```
pub fn scan_range(
    _options_1: &serde_json::Value,
    _range_2: &serde_json::Value,
    _today_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanRange")
}

/// ```typescript
/// run(incremental: boolean | undefined)
/// ```
pub fn scan_range_run(_incremental_1: Option<bool>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// evaluateRange(options: GateOptions, range: Extract<Range, { kind: "range" | "full" }>, threshold: Severity | "none", today: string, event: NonNullable<CiGateDecision["event"]>): Promise<GateResult>
/// ```
pub fn evaluate_range(
    _options_1: &serde_json::Value,
    _range_2: &serde_json::Value,
    _threshold_3: &serde_json::Value,
    _today_4: &str,
    _event_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateRange")
}

/// ```typescript
/// runCiGate(options: GateOptions): Promise<GateResult>
/// ```
pub fn run_ci_gate(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runCiGate")
}
