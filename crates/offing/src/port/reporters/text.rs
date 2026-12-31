//! Scaffold for `src/reporters/text.ts`.

const SOURCE: &str = "src/reporters/text.ts";

/// ```typescript
/// formatCoverageList(values: readonly string[]): string
/// ```
pub fn format_coverage_list(_values_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "formatCoverageList")
}

/// ```typescript
/// formatCoveragePaths(values: readonly string[]): string
/// ```
pub fn format_coverage_paths(_values_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "formatCoveragePaths")
}

/// ```typescript
/// deriveScanCoverage(result: ScanResult): ScanCoverage
/// ```
pub fn derive_scan_coverage(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanCoverage> {
    crate::stub(SOURCE, "deriveScanCoverage")
}

/// ```typescript
/// callback_44_49(reference)
/// ```
pub fn derive_scan_coverage_callback_44_49(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_49")
}

/// ```typescript
/// callback_45_48(reference)
/// ```
pub fn derive_scan_coverage_callback_45_48(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_48")
}

/// ```typescript
/// resolveCoverage(result: ScanResult, coverage?: ScanCoverage): ScanCoverage
/// ```
pub fn resolve_coverage(
    _result_1: &crate::types::ScanResult,
    _coverage_2: Option<&crate::types::ScanCoverage>,
) -> crate::StubResult<crate::types::ScanCoverage> {
    crate::stub(SOURCE, "resolveCoverage")
}

/// ```typescript
/// renderEmptyScanHelp(result: ScanResult, coverage?: ScanCoverage): string[]
/// ```
pub fn render_empty_scan_help(
    _result_1: &crate::types::ScanResult,
    _coverage_2: Option<&crate::types::ScanCoverage>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderEmptyScanHelp")
}

/// ```typescript
/// renderFirstRunSummary(result: ScanResult, showAll?: boolean): string[]
/// ```
pub fn render_first_run_summary(
    _result_1: &crate::types::ScanResult,
    _show_all_2: Option<bool>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderFirstRunSummary")
}

/// ```typescript
/// impactLine(impact: NonNullable<ScanResult["findings"][number]["impact"]>): string
/// ```
pub fn impact_line(_impact_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "impactLine")
}

/// ```typescript
/// affectedPackageLines({ affectedPackages, packages }: ScanResult["findings"][number]): string[]
/// ```
pub fn affected_package_lines(_binding_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "affectedPackageLines")
}

/// ```typescript
/// packageReportLines(findings: ScanResult["findings"]): string[]
/// ```
pub fn package_report_lines(_findings_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "packageReportLines")
}

/// ```typescript
/// callback_118_42(group)
/// ```
pub fn package_report_lines_callback_118_42(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_42")
}

/// ```typescript
/// callback_121_27(f)
/// ```
pub fn package_report_lines_callback_118_42_callback_121_27(
    _f_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_27")
}

/// ```typescript
/// findingTextLines(finding: ScanResult["findings"][number]): string[]
/// ```
pub fn finding_text_lines(_finding_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findingTextLines")
}

/// ```typescript
/// policyReportLines(result: ScanResult): string[]
/// ```
pub fn policy_report_lines(_result_1: &crate::types::ScanResult) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "policyReportLines")
}

/// ```typescript
/// callback_152_52(violation)
/// ```
pub fn policy_report_lines_callback_152_52(
    _violation_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_52")
}

/// ```typescript
/// scanSubject(result: ScanResult): string[]
/// ```
pub fn scan_subject(_result_1: &crate::types::ScanResult) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "scanSubject")
}

/// ```typescript
/// callback_158_37({ kind })
/// ```
pub fn scan_subject_callback_158_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_158_37")
}

/// ```typescript
/// callback_159_37({ status })
/// ```
pub fn scan_subject_callback_159_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_159_37")
}

/// ```typescript
/// callback_162_20({ kind, purl, version })
/// ```
pub fn scan_subject_callback_162_20(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_20")
}

/// ```typescript
/// countLines(shown: number, omitted: number): string[]
/// ```
pub fn count_lines(_shown_1: f64, _omitted_2: f64) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "countLines")
}

/// ```typescript
/// unclassifiedLines(result: ScanResult): string[]
/// ```
pub fn unclassified_lines(_result_1: &crate::types::ScanResult) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "unclassifiedLines")
}

/// ```typescript
/// baselineLine(state: NonNullable<ScanResult["suppressions"]>): string
/// ```
pub fn baseline_line(_state_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "baselineLine")
}

/// ```typescript
/// renderText(result: ScanResult, options: TextOptions = {}): string
/// ```
pub fn render_text(
    _result_1: &crate::types::ScanResult,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderText")
}

/// ```typescript
/// render(result, options = {})
/// ```
pub fn render(
    _result_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "render")
}

/// ```typescript
/// renderFindingText(finding: ScanResult["findings"][number]): string
/// ```
pub fn render_finding_text(_finding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderFindingText")
}

/// ```typescript
/// callback_268_29(usage)
/// ```
pub fn render_finding_text_callback_268_29(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_268_29")
}

/// ```typescript
/// callback_274_56(source)
/// ```
pub fn render_finding_text_callback_274_56(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_274_56")
}

/// ```typescript
/// renderUpgradePath(path: UpgradePath): string[]
/// ```
pub fn render_upgrade_path(_path_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderUpgradePath")
}

/// ```typescript
/// callback_286_7(line)
/// ```
pub fn render_upgrade_path_callback_286_7(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_286_7")
}

/// ```typescript
/// renderMigrationPacketText(packet: MigrationPacket): string
/// ```
pub fn render_migration_packet_text(_packet_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderMigrationPacketText")
}

/// ```typescript
/// callback_300_33(path)
/// ```
pub fn render_migration_packet_text_callback_300_33(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_300_33")
}

/// ```typescript
/// callback_303_31(constraint)
/// ```
pub fn render_migration_packet_text_callback_303_31(
    _constraint_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_303_31")
}

/// ```typescript
/// callback_306_25(step, index)
/// ```
pub fn render_migration_packet_text_callback_306_25(
    _step_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_306_25")
}

/// ```typescript
/// callback_310_32(verification)
/// ```
pub fn render_migration_packet_text_callback_310_32(
    _verification_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_310_32")
}

/// ```typescript
/// callback_313_27(source)
/// ```
pub fn render_migration_packet_text_callback_313_27(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_313_27")
}
