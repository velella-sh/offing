//! Scaffold for `src/rollup.ts`.

const SOURCE: &str = "src/rollup.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn rollup_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// isCount(value: unknown): boolean
/// ```
pub fn is_count(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCount")
}

/// ```typescript
/// isCountRecord(value: unknown): boolean
/// ```
pub fn is_count_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCountRecord")
}

/// ```typescript
/// callback_99_50(severity)
/// ```
pub fn is_count_record_callback_99_50(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_50")
}

/// ```typescript
/// isStringArray(value: unknown): boolean
/// ```
pub fn is_string_array(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isStringArray")
}

/// ```typescript
/// callback_103_46(item)
/// ```
pub fn is_string_array_callback_103_46(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_46")
}

/// ```typescript
/// isFleetGroup(value: unknown): boolean
/// ```
pub fn is_fleet_group(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFleetGroup")
}

/// ```typescript
/// isFleetRepository(value: unknown): boolean
/// ```
pub fn is_fleet_repository(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFleetRepository")
}

/// ```typescript
/// isFleetDeadline(value: unknown): boolean
/// ```
pub fn is_fleet_deadline(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFleetDeadline")
}

/// ```typescript
/// isFleetCompliance(value: unknown): boolean
/// ```
pub fn is_fleet_compliance(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFleetCompliance")
}

/// ```typescript
/// callback_147_18(reason)
/// ```
pub fn is_fleet_compliance_callback_147_18(
    _reason_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_18")
}

/// ```typescript
/// isFleetStatus(value: unknown): boolean
/// ```
pub fn is_fleet_status(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFleetStatus")
}

/// ```typescript
/// isFleetResult(value: unknown): value is FleetResult
/// ```
pub fn is_fleet_result(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFleetResult")
}

/// ```typescript
/// repositoryNameFromPath(path: string): string
/// ```
pub fn repository_name_from_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repositoryNameFromPath")
}

/// ```typescript
/// productOf(ruleId: string): string
/// ```
pub fn product_of(_rule_id_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "productOf")
}

/// ```typescript
/// emptyCounts(): SeverityCounts
/// ```
pub fn empty_counts() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyCounts")
}

/// ```typescript
/// callback_206_48(severity)
/// ```
pub fn empty_counts_callback_206_48(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_48")
}

/// ```typescript
/// sortedGroups(groups: Map<string, { findings: number; repositories: Set<string>; severities: SeverityCounts }>): RollupGroup[]
/// ```
pub fn sorted_groups(_groups_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sortedGroups")
}

/// ```typescript
/// callback_213_10([name, group])
/// ```
pub fn sorted_groups_callback_213_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_10")
}

/// ```typescript
/// callback_219_11(left, right)
/// ```
pub fn sorted_groups_callback_219_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_11")
}

/// ```typescript
/// repositorySummaries(repoMap: ReadonlyMap<string, RepoAccumulator>): RollupRepository[]
/// ```
pub fn repository_summaries(
    _repo_map_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositorySummaries")
}

/// ```typescript
/// callback_231_10([name, repo])
/// ```
pub fn repository_summaries_callback_231_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_10")
}

/// ```typescript
/// callback_242_11(left, right)
/// ```
pub fn repository_summaries_callback_242_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_242_11")
}

/// ```typescript
/// deadlineSummaries(deadlineMap: ReadonlyMap<string, { findings: number; repositories: Set<string> }>): RollupDeadline[]
/// ```
pub fn deadline_summaries(
    _deadline_map_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "deadlineSummaries")
}

/// ```typescript
/// callback_249_10([deadline, entry])
/// ```
pub fn deadline_summaries_callback_249_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_249_10")
}

/// ```typescript
/// callback_254_11(left, right)
/// ```
pub fn deadline_summaries_callback_254_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_254_11")
}

/// ```typescript
/// repositoryFor(repoMap: Map<string, RepoAccumulator>, input: RollupInput): RepoAccumulator
/// ```
pub fn repository_for(
    _repo_map_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repositoryFor")
}

/// ```typescript
/// rollup(inputs: readonly RollupInput[]): RollupResult
/// ```
pub fn rollup(_inputs_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rollup")
}

/// ```typescript
/// add(groups: typeof products, name: string, repository: string, severity: Severity): void
/// ```
pub fn rollup_add(
    _groups_1: &serde_json::Value,
    _name_2: &str,
    _repository_3: &str,
    _severity_4: &crate::types::Severity,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// readJson(path: string): Promise<unknown>
/// ```
pub fn read_json(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readJson")
}

/// ```typescript
/// readRollupOwners(ownersFile?: string): Promise<Record<string, string>>
/// ```
pub fn read_rollup_owners(_owners_file_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRollupOwners")
}

/// ```typescript
/// callback_338_32(owner)
/// ```
pub fn read_rollup_owners_callback_338_32(
    _owner_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_338_32")
}

/// ```typescript
/// rollupFiles(reportPaths: readonly string[], ownersFile?: string): Promise<RollupDocument>
/// ```
pub fn rollup_files(
    _report_paths_1: &[String],
    _owners_file_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rollupFiles")
}

/// ```typescript
/// addCounts(target: SeverityCounts, source: SeverityCounts): void
/// ```
pub fn add_counts(
    _target_1: &serde_json::Value,
    _source_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addCounts")
}

/// ```typescript
/// mergeGroups(groups: readonly RollupGroup[]): RollupGroup[]
/// ```
pub fn merge_groups(_groups_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "mergeGroups")
}

/// ```typescript
/// aggregateStatus({
///   name,
///   host,
///   defaultBranch,
///   commit,
///   status,
///   reason,
///   compliance,
/// }: FleetRepositoryStatus): FleetRepositoryStatus
/// ```
pub fn aggregate_status(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "aggregateStatus")
}

/// ```typescript
/// mergeFleetReports(reports: readonly RollupDocument[], owners: Record<string, string>): FleetResult
/// ```
pub fn merge_fleet_reports(
    _reports_1: &[serde_json::Value],
    _owners_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeFleetReports")
}

/// ```typescript
/// callback_434_44(report)
/// ```
pub fn merge_fleet_reports_callback_434_44(
    _report_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_434_44")
}

/// ```typescript
/// callback_439_7(a, b)
/// ```
pub fn merge_fleet_reports_callback_439_7(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_439_7")
}

/// ```typescript
/// repositoryOwners(repositories: readonly RollupRepository[]): RollupGroup[]
/// ```
pub fn repository_owners(
    _repositories_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryOwners")
}

/// ```typescript
/// callback_450_15({ findings })
/// ```
pub fn repository_owners_callback_450_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_450_15")
}

/// ```typescript
/// callback_451_12(repo)
/// ```
pub fn repository_owners_callback_451_12(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_451_12")
}

/// ```typescript
/// renderRollupText(result: RollupDocument): string
/// ```
pub fn render_rollup_text(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRollupText")
}

/// ```typescript
/// section(title: string, groups: RollupGroup[]): void
/// ```
pub fn render_rollup_text_section(
    _title_1: &str,
    _groups_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "section")
}

/// ```typescript
/// callback_468_17(severity)
/// ```
pub fn render_rollup_text_section_callback_468_17(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_468_17")
}

/// ```typescript
/// callback_469_14(severity)
/// ```
pub fn render_rollup_text_section_callback_469_14(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_469_14")
}

/// ```typescript
/// callback_478_17(severity)
/// ```
pub fn render_rollup_text_callback_478_17(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_478_17")
}

/// ```typescript
/// callback_479_14(severity)
/// ```
pub fn render_rollup_text_callback_479_14(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_479_14")
}

/// ```typescript
/// escapeHtml(value: string | number): string
/// ```
pub fn escape_html(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeHtml")
}

/// ```typescript
/// callback_500_44(char)
/// ```
pub fn escape_html_callback_500_44(
    _char_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_500_44")
}

/// ```typescript
/// severityBadges(severities: SeverityCounts): string
/// ```
pub fn severity_badges(_severities_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "severityBadges")
}

/// ```typescript
/// repositoryRows(result: RollupDocument): string[]
/// ```
pub fn repository_rows(_result_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "repositoryRows")
}

/// ```typescript
/// callback_530_34(repo)
/// ```
pub fn repository_rows_callback_530_34(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_530_34")
}

/// ```typescript
/// deadlineTableRows(result: RollupDocument): string[]
/// ```
pub fn deadline_table_rows(_result_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "deadlineTableRows")
}

/// ```typescript
/// callback_548_31(dl)
/// ```
pub fn deadline_table_rows_callback_548_31(
    _dl_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_548_31")
}

/// ```typescript
/// callback_549_39(r)
/// ```
pub fn deadline_table_rows_callback_548_31_callback_549_39(
    _r_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_549_39")
}

/// ```typescript
/// productTableRows(result: RollupDocument): string[]
/// ```
pub fn product_table_rows(_result_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "productTableRows")
}

/// ```typescript
/// callback_561_31(group)
/// ```
pub fn product_table_rows_callback_561_31(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_561_31")
}

/// ```typescript
/// callback_562_42(r)
/// ```
pub fn product_table_rows_callback_561_31_callback_562_42(
    _r_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_562_42")
}

/// ```typescript
/// ownerTableRows(result: RollupDocument): string[]
/// ```
pub fn owner_table_rows(_result_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "ownerTableRows")
}

/// ```typescript
/// callback_575_29(group)
/// ```
pub fn owner_table_rows_callback_575_29(
    _group_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_575_29")
}

/// ```typescript
/// callback_576_42(r)
/// ```
pub fn owner_table_rows_callback_575_29_callback_576_42(
    _r_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_576_42")
}

/// ```typescript
/// tableSection(heading: string, columns: readonly string[], rows: readonly string[]): string[]
/// ```
pub fn table_section(
    _heading_1: &str,
    _columns_2: &[String],
    _rows_3: &[String],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "tableSection")
}

/// ```typescript
/// callback_594_31(column)
/// ```
pub fn table_section_callback_594_31(
    _column_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_594_31")
}

/// ```typescript
/// fleetStatusTable(result: RollupDocument): string[]
/// ```
pub fn fleet_status_table(_result_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "fleetStatusTable")
}

/// ```typescript
/// callback_604_55(repo)
/// ```
pub fn fleet_status_table_callback_604_55(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_604_55")
}

/// ```typescript
/// callback_605_44(repo)
/// ```
pub fn fleet_status_table_callback_605_44(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_605_44")
}

/// ```typescript
/// renderRollupHtml(result: RollupDocument): string
/// ```
pub fn render_rollup_html(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderRollupHtml")
}
