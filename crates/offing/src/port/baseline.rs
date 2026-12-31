//! Scaffold for `src/baseline.ts`.

const SOURCE: &str = "src/baseline.ts";

/// ```typescript
/// validHistory(history: unknown): BaselineHistoryEntry[]
/// ```
pub fn valid_history(_history_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "validHistory")
}

/// ```typescript
/// callback_48_5(entry): entry is BaselineHistoryEntry
/// ```
pub fn valid_history_callback_48_5(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_48_5")
}

/// ```typescript
/// appendHistory(history: readonly BaselineHistoryEntry[] | undefined, entry: BaselineHistoryEntry): BaselineHistoryEntry[]
/// ```
pub fn append_history(
    _history_1: Option<&[serde_json::Value]>,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "appendHistory")
}

/// ```typescript
/// callback_62_11(left, right)
/// ```
pub fn append_history_callback_62_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_11")
}

/// ```typescript
/// seedHistory(baseline: Baseline): BaselineHistoryEntry[]
/// ```
pub fn seed_history(_baseline_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "seedHistory")
}

/// ```typescript
/// isHistoryPair(history: readonly BaselineHistoryEntry[]): history is readonly [BaselineHistoryEntry, BaselineHistoryEntry]
/// ```
pub fn is_history_pair(_history_1: &[serde_json::Value]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isHistoryPair")
}

/// ```typescript
/// debtTrendLine(history: readonly BaselineHistoryEntry[]): string
/// ```
pub fn debt_trend_line(_history_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "debtTrendLine")
}

/// ```typescript
/// findingFingerprint(finding: Finding): string
/// ```
pub fn finding_fingerprint(_finding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "findingFingerprint")
}

/// ```typescript
/// callback_92_11(usage)
/// ```
pub fn finding_fingerprint_callback_92_11(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_11")
}

/// ```typescript
/// callback_93_11(left, right)
/// ```
pub fn finding_fingerprint_callback_93_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_11")
}

/// ```typescript
/// suppressionIssues(entry: Suppression): string[]
/// ```
pub fn suppression_issues(_entry_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "suppressionIssues")
}

/// ```typescript
/// createBaseline(result: ScanResult, suppression: Suppression = {}, previous?: Baseline): Baseline
/// ```
pub fn create_baseline(
    _result_1: &crate::types::ScanResult,
    _suppression_2: Option<&serde_json::Value>,
    _previous_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createBaseline")
}

/// ```typescript
/// callback_133_71([, value])
/// ```
pub fn create_baseline_callback_133_71(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_71")
}

/// ```typescript
/// callback_138_35(finding)
/// ```
pub fn create_baseline_callback_138_35(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_35")
}

/// ```typescript
/// writeBaseline(path: string, baseline: Baseline): Promise<void>
/// ```
pub fn write_baseline(_path_1: &str, _baseline_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeBaseline")
}

/// ```typescript
/// readBaseline(path: string): Promise<Baseline>
/// ```
pub fn read_baseline(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBaseline")
}

/// ```typescript
/// parseBaseline(text: string, path: string): Baseline
/// ```
pub fn parse_baseline(_text_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseBaseline")
}

/// ```typescript
/// mergeBaselines(baselines: readonly Baseline[]): Baseline
/// ```
pub fn merge_baselines(_baselines_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeBaselines")
}

/// ```typescript
/// callback_192_49(baseline)
/// ```
pub fn merge_baselines_callback_192_49(
    _baseline_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_49")
}

/// ```typescript
/// callback_196_33(baseline)
/// ```
pub fn merge_baselines_callback_196_33(
    _baseline_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_196_33")
}

/// ```typescript
/// readBaselines(paths: readonly string[]): Promise<Baseline>
/// ```
pub fn read_baselines(_paths_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBaselines")
}

/// ```typescript
/// callback_203_53(path)
/// ```
pub fn read_baselines_callback_203_53(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_53")
}

/// ```typescript
/// daysBetween(from: string, to: string): number
/// ```
pub fn days_between(_from_1: &str, _to_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "daysBetween")
}

/// ```typescript
/// expiringSuppressions(matched: readonly BaselineEntry[], today: string, warnWithinDays: number): Array<BaselineEntry & { daysLeft: number }>
/// ```
pub fn expiring_suppressions(
    _matched_1: &[serde_json::Value],
    _today_2: &str,
    _warn_within_days_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "expiringSuppressions")
}

/// ```typescript
/// callback_250_13(entry): entry is BaselineEntry & { expires: string }
/// ```
pub fn expiring_suppressions_callback_250_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_250_13")
}

/// ```typescript
/// callback_251_10(entry)
/// ```
pub fn expiring_suppressions_callback_251_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_10")
}

/// ```typescript
/// callback_252_13(entry)
/// ```
pub fn expiring_suppressions_callback_252_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_252_13")
}

/// ```typescript
/// callback_254_7(left, right)
/// ```
pub fn expiring_suppressions_callback_254_7(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_254_7")
}

/// ```typescript
/// expiryLine(entry: BaselineEntry & { daysLeft: number }): string
/// ```
pub fn expiry_line(_entry_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "expiryLine")
}

/// ```typescript
/// callback_266_12(part)
/// ```
pub fn expiry_line_callback_266_12(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_266_12")
}

/// ```typescript
/// expiredLine(entry: ExpiredSuppression): string
/// ```
pub fn expired_line(_entry_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "expiredLine")
}

/// ```typescript
/// callback_274_12(part)
/// ```
pub fn expired_line_callback_274_12(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_274_12")
}

/// ```typescript
/// isExpired(entry: BaselineEntry, today: string | undefined): entry is BaselineEntry & { expires: string }
/// ```
pub fn is_expired(_entry_1: &serde_json::Value, _today_2: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isExpired")
}

/// ```typescript
/// indexByFingerprint(baseline: Baseline): Map<string, BaselineEntry[]>
/// ```
pub fn index_by_fingerprint(
    _baseline_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexByFingerprint")
}

/// ```typescript
/// expiredFrom(entry: BaselineEntry & { expires: string }, today: string | undefined): ExpiredSuppression
/// ```
pub fn expired_from(
    _entry_1: &serde_json::Value,
    _today_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "expiredFrom")
}

/// ```typescript
/// suppressionRef(entry: BaselineEntry & { expires: string }, extra: object): SuppressionRef
/// ```
pub fn suppression_ref(
    _entry_1: &serde_json::Value,
    _extra_2: &serde_json::Value,
) -> crate::StubResult<crate::types::SuppressionRef> {
    crate::stub(SOURCE, "suppressionRef")
}

/// ```typescript
/// sortExpired(expired: readonly ExpiredSuppression[]): ExpiredSuppression[]
/// ```
pub fn sort_expired(_expired_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortExpired")
}

/// ```typescript
/// callback_317_34(entry)
/// ```
pub fn sort_expired_callback_317_34(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_317_34")
}

/// ```typescript
/// callback_318_5(left, right)
/// ```
pub fn sort_expired_callback_318_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_318_5")
}

/// ```typescript
/// suppressionState(hidden: number, expired: readonly ExpiredSuppression[], expiring: ReturnType<typeof expiringSuppressions>, options: ApplyBaselineOptions): SuppressionState
/// ```
pub fn suppression_state(
    _hidden_1: f64,
    _expired_2: &[serde_json::Value],
    _expiring_3: &serde_json::Value,
    _options_4: &serde_json::Value,
) -> crate::StubResult<crate::types::SuppressionState> {
    crate::stub(SOURCE, "suppressionState")
}

/// ```typescript
/// callback_334_28(entry)
/// ```
pub fn suppression_state_callback_334_28(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_28")
}

/// ```typescript
/// callback_337_26(entry)
/// ```
pub fn suppression_state_callback_337_26(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_337_26")
}

/// ```typescript
/// evaluateBaseline(result: ScanResult, baseline: Baseline, options: ApplyBaselineOptions = {}): { result: ScanResult; expired: ExpiredSuppression[]; suppressed: Finding[] }
/// ```
pub fn evaluate_baseline(
    _result_1: &crate::types::ScanResult,
    _baseline_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateBaseline")
}

/// ```typescript
/// callback_357_43(finding)
/// ```
pub fn evaluate_baseline_callback_357_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_357_43")
}

/// ```typescript
/// callback_361_33(entry)
/// ```
pub fn evaluate_baseline_callback_357_43_callback_361_33(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_361_33")
}

/// ```typescript
/// callback_378_35(entry)
/// ```
pub fn evaluate_baseline_callback_378_35(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_378_35")
}

/// ```typescript
/// applyBaseline(result: ScanResult, baseline: Baseline, options: ApplyBaselineOptions = {}): ScanResult
/// ```
pub fn apply_baseline(
    _result_1: &crate::types::ScanResult,
    _baseline_2: &serde_json::Value,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "applyBaseline")
}

/// ```typescript
/// expiredSuppressionsFail(policy: ExpiredPolicy | undefined, expired: readonly ExpiredSuppression[]): boolean
/// ```
pub fn expired_suppressions_fail(
    _policy_1: Option<&serde_json::Value>,
    _expired_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "expiredSuppressionsFail")
}
