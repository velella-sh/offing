//! Scaffold for `src/migrate/index.ts`.

const SOURCE: &str = "src/migrate/index.ts";

/// ```typescript
/// scan(root: string): Promise<ScanResult>
/// ```
pub fn scan(_root_1: &str) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// cleanRepository(path: string): Promise<{ root: string; head: string }>
/// ```
pub fn clean_repository(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cleanRepository")
}

/// ```typescript
/// callback_40_73()
/// ```
pub fn clean_repository_callback_40_73() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_73")
}

/// ```typescript
/// selectFindings(scanned: ScanResult, findingId: string | undefined): Promise<Finding[]>
/// ```
pub fn select_findings(
    _scanned_1: &crate::types::ScanResult,
    _finding_id_2: Option<&str>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "selectFindings")
}

/// ```typescript
/// callback_54_43(candidate)
/// ```
pub fn select_findings_callback_54_43(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_43")
}

/// ```typescript
/// migrationBranch(findingId: string): string
/// ```
pub fn migration_branch(_finding_id_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "migrationBranch")
}

/// ```typescript
/// recordMigration(root: string, worktree: string, branch: string, finding: Finding, before: ScanResult, affectedFiles: readonly string[]): Promise<MigrationOutcome>
/// ```
pub fn record_migration(
    _root_1: &str,
    _worktree_2: &str,
    _branch_3: &str,
    _finding_4: &crate::types::Finding,
    _before_5: &crate::types::ScanResult,
    _affected_files_6: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recordMigration")
}

/// ```typescript
/// callback_85_5(candidate)
/// ```
pub fn record_migration_callback_85_5(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_5")
}

/// ```typescript
/// callback_94_36(file)
/// ```
pub fn record_migration_callback_94_36(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_36")
}

/// ```typescript
/// migrateFinding(repository: { root: string; head: string }, finding: Finding, options: MigrationOptions): Promise<MigrationOutcome>
/// ```
pub fn migrate_finding(
    _repository_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _options_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "migrateFinding")
}

/// ```typescript
/// runMigrations(options: MigrationOptions): Promise<MigrationOutcome[]>
/// ```
pub fn run_migrations(_options_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runMigrations")
}
