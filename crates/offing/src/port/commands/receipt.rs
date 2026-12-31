//! Scaffold for `src/commands/receipt.ts`.

const SOURCE: &str = "src/commands/receipt.ts";

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_25_45(state)
/// ```
pub fn run_callback_25_45(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_45")
}

/// ```typescript
/// renderRequestedReceipt(state: Gated, beforePath: string, receipt: Receipt, before: ScanResult, after: ScanResult): Promise<string>
/// ```
pub fn render_requested_receipt(
    _state_1: &serde_json::Value,
    _before_path_2: &str,
    _receipt_3: &serde_json::Value,
    _before_4: &crate::types::ScanResult,
    _after_5: &crate::types::ScanResult,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRequestedReceipt")
}

/// ```typescript
/// shellWord(path: string): string
/// ```
pub fn shell_word(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "shellWord")
}

/// ```typescript
/// isJsonObject(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_json_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isJsonObject")
}

/// ```typescript
/// findingLocationProblem(location: unknown): string | undefined
/// ```
pub fn finding_location_problem(
    _location_1: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "findingLocationProblem")
}

/// ```typescript
/// verificationEntriesProblem(verification: unknown): string | undefined
/// ```
pub fn verification_entries_problem(
    _verification_1: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "verificationEntriesProblem")
}

/// ```typescript
/// findingMigrationProblem(migration: unknown): string | undefined
/// ```
pub fn finding_migration_problem(
    _migration_1: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "findingMigrationProblem")
}

/// ```typescript
/// scanFindingProblem(value: unknown): string | undefined
/// ```
pub fn scan_finding_problem(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "scanFindingProblem")
}

/// ```typescript
/// scanDataProblem(value: unknown): string | undefined
/// ```
pub fn scan_data_problem(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "scanDataProblem")
}

/// ```typescript
/// isScanIdentity(value: unknown): boolean
/// ```
pub fn is_scan_identity(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isScanIdentity")
}

/// ```typescript
/// scanReportProblem(value: unknown): string | undefined
/// ```
pub fn scan_report_problem(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "scanReportProblem")
}

/// ```typescript
/// callback_160_67(entry)
/// ```
pub fn scan_report_problem_callback_160_67(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_67")
}

/// ```typescript
/// readReceiptBaseline(path: string): Promise<ScanResult | string>
/// ```
pub fn read_receipt_baseline(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readReceiptBaseline")
}
