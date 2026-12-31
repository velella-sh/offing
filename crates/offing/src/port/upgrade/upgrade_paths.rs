//! Scaffold for `src/upgrade/upgrade-paths.ts`.

const SOURCE: &str = "src/upgrade/upgrade-paths.ts";

/// ```typescript
/// resolveQuery(options: UpgradePathsOptions)
/// ```
pub fn resolve_query(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveQuery")
}

/// ```typescript
/// blockerLog()
/// ```
pub fn blocker_log() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blockerLog")
}

/// ```typescript
/// block(blocker: UpgradePathBlocker): void
/// ```
pub fn blocker_log_block(_blocker_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "block")
}

/// ```typescript
/// callback_38_37(s)
/// ```
pub fn blocker_log_block_callback_38_37(
    _s_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_37")
}

/// ```typescript
/// sorted(): UpgradePathBlocker[]
/// ```
pub fn blocker_log_sorted() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sorted")
}

/// ```typescript
/// callback_42_36([a], [b])
/// ```
pub fn blocker_log_sorted_callback_42_36(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_36")
}

/// ```typescript
/// callback_42_72([, value])
/// ```
pub fn blocker_log_sorted_callback_42_72(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_72")
}

/// ```typescript
/// statusOf(found: boolean, exhausted: boolean, gaps: boolean): UpgradePathsResult["status"]
/// ```
pub fn status_of(
    _found_1: bool,
    _exhausted_2: bool,
    _gaps_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "statusOf")
}

/// ```typescript
/// reasonOf(status: UpgradePathsResult["status"], paths: readonly UpgradePath[], maxStates: number): string
/// ```
pub fn reason_of(
    _status_1: &serde_json::Value,
    _paths_2: &[serde_json::Value],
    _max_states_3: f64,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reasonOf")
}

/// ```typescript
/// startSupportOf(domains: readonly Domain[], unsupported: ReadonlyMap<string, SupportOptimizerUnknown>): UpgradePathsResult["startSupport"]
/// ```
pub fn start_support_of(
    _domains_1: &[serde_json::Value],
    _unsupported_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "startSupportOf")
}

/// ```typescript
/// callback_65_22({ purl, start: version })
/// ```
pub fn start_support_of_callback_65_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_22")
}

/// ```typescript
/// tupleContext(options: UpgradePathsOptions, { asOf, evidence, scope, observedAt, allowUnsupportedIntermediates }: ReturnType<typeof resolveQuery>, domains: readonly Domain[], tables: readonly CompatibilityTable[], block: TupleContext["block"]): TupleContext
/// ```
pub fn tuple_context(
    _options_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
    _domains_3: &[serde_json::Value],
    _tables_4: &[serde_json::Value],
    _block_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "tupleContext")
}

/// ```typescript
/// upgradePaths(options: UpgradePathsOptions): UpgradePathsResult
/// ```
pub fn upgrade_paths(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "upgradePaths")
}

/// ```typescript
/// supportAllows(tuple: readonly string[])
/// ```
pub fn upgrade_paths_support_allows(_tuple_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "supportAllows")
}

/// ```typescript
/// callback_113_39(domain)
/// ```
pub fn upgrade_paths_callback_113_39(
    _domain_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_39")
}

/// ```typescript
/// callback_118_30(entry)
/// ```
pub fn upgrade_paths_callback_118_30(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_30")
}

/// ```typescript
/// callback_127_31({ purl, target: version })
/// ```
pub fn upgrade_paths_callback_127_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_31")
}
