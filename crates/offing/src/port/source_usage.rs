//! Scaffold for `src/source-usage.ts`.

const SOURCE: &str = "src/source-usage.ts";

/// ```typescript
/// requiredAt<K, V>(map: ReadonlyMap<K, V>, key: K): V
/// ```
pub fn required_at(
    _map_1: &serde_json::Value,
    _key_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requiredAt")
}

/// ```typescript
/// openUsageResults(contracts: readonly SourceUsageContract[]): UsageResults
/// ```
pub fn open_usage_results(
    _contracts_1: &[crate::types::SourceUsageContract],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "openUsageResults")
}

/// ```typescript
/// callback_50_64(contract)
/// ```
pub fn open_usage_results_callback_50_64(
    _contract_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_64")
}

/// ```typescript
/// callback_51_59(contract)
/// ```
pub fn open_usage_results_callback_51_59(
    _contract_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_59")
}

/// ```typescript
/// push(contractId: string, usage: SourceUsage): void
/// ```
pub fn open_usage_results_push(
    _contract_id_1: &str,
    _usage_2: &crate::types::SourceUsage,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "push")
}

/// ```typescript
/// startFile(): void
/// ```
pub fn open_usage_results_start_file() -> crate::StubResult<()> {
    crate::stub(SOURCE, "startFile")
}

/// ```typescript
/// matchImportUsage(scan: FileScan, contractId: string, matcher: ImportUsageMatcher): void
/// ```
pub fn match_import_usage(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchImportUsage")
}

/// ```typescript
/// matchConfigKeyUsage(scan: FileScan, contractId: string, matcher: ConfigUsageMatcher): void
/// ```
pub fn match_config_key_usage(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchConfigKeyUsage")
}

/// ```typescript
/// matchFileUsage(scan: FileScan, contractId: string, matcher: UsageMatcher): void
/// ```
pub fn match_file_usage(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &crate::types::UsageMatcher,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchFileUsage")
}

/// ```typescript
/// matchFileContract(scan: FileScan, contract: SourceUsageContract, hasParser: boolean): void
/// ```
pub fn match_file_contract(
    _scan_1: &serde_json::Value,
    _contract_2: &crate::types::SourceUsageContract,
    _has_parser_3: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchFileContract")
}

/// ```typescript
/// openFileScan(file: SourceFile, lines: readonly string[], push: (contractId: string, usage: SourceUsage) => void): FileScan
/// ```
pub fn open_file_scan(
    _file_1: &serde_json::Value,
    _lines_2: &[String],
    _push_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "openFileScan")
}

/// ```typescript
/// callback_114_33(line)
/// ```
pub fn open_file_scan_callback_114_33(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_114_33")
}

/// ```typescript
/// callback_123_31(reference)
/// ```
pub fn open_file_scan_callback_123_31(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_31")
}

/// ```typescript
/// scanSourceFile(file: SourceFile, contracts: readonly SourceUsageContract[], options: SourceUsageOptions, usage: UsageResults): Promise<void>
/// ```
pub fn scan_source_file(
    _file_1: &serde_json::Value,
    _contracts_2: &[crate::types::SourceUsageContract],
    _options_3: &serde_json::Value,
    _usage_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanSourceFile")
}

/// ```typescript
/// callback_145_44(contract)
/// ```
pub fn scan_source_file_callback_145_44(
    _contract_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_44")
}

/// ```typescript
/// callback_145_81(matcher)
/// ```
pub fn scan_source_file_callback_145_44_callback_145_81(
    _matcher_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_81")
}

/// ```typescript
/// compareUsagePosition(left: SourceUsage, right: SourceUsage): number
/// ```
pub fn compare_usage_position(
    _left_1: &crate::types::SourceUsage,
    _right_2: &crate::types::SourceUsage,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareUsagePosition")
}

/// ```typescript
/// summarizeUsage(contracts: readonly SourceUsageContract[], usage: UsageResults): SourceUsageAnalysis[]
/// ```
pub fn summarize_usage(
    _contracts_1: &[crate::types::SourceUsageContract],
    _usage_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::SourceUsageAnalysis>> {
    crate::stub(SOURCE, "summarizeUsage")
}

/// ```typescript
/// callback_162_24(contract)
/// ```
pub fn summarize_usage_callback_162_24(
    _contract_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_24")
}

/// ```typescript
/// analyzeSourceUsage(root: string, contracts: readonly SourceUsageContract[], options: SourceUsageOptions = {}): Promise<SourceUsageAnalysis[]>
/// ```
pub fn analyze_source_usage(
    _root_1: &str,
    _contracts_2: &[crate::types::SourceUsageContract],
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::SourceUsageAnalysis>> {
    crate::stub(SOURCE, "analyzeSourceUsage")
}

/// ```typescript
/// callback_171_55(contract)
/// ```
pub fn analyze_source_usage_callback_171_55(
    _contract_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_55")
}

/// ```typescript
/// callback_171_91(matcher)
/// ```
pub fn analyze_source_usage_callback_171_55_callback_171_91(
    _matcher_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_91")
}

/// ```typescript
/// include(language)
/// ```
pub fn analyze_source_usage_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}
