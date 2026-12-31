//! Scaffold for `src/upgrade-completeness/render.ts`.

const SOURCE: &str = "src/upgrade-completeness/render.ts";

/// ```typescript
/// actionsLock(root: string)
/// ```
pub fn actions_lock(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionsLock")
}

/// ```typescript
/// callback_33_58(error: NodeJS.ErrnoException)
/// ```
pub fn actions_lock_callback_33_58(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_58")
}

/// ```typescript
/// readSnapshot(repository: string, sha: string, providers: readonly SnapshotProvider[]): Promise<Snapshot>
/// ```
pub fn read_snapshot(
    _repository_1: &str,
    _sha_2: &str,
    _providers_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readSnapshot")
}

/// ```typescript
/// callback_53_51(provider)
/// ```
pub fn read_snapshot_callback_53_51(
    _provider_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_51")
}

/// ```typescript
/// inspectUpgradeRefs(options: ReviewInputs)
/// ```
pub fn inspect_upgrade_refs(
    _options_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectUpgradeRefs")
}

/// ```typescript
/// read(sha: string): Promise<Snapshot>
/// ```
pub fn inspect_upgrade_refs_read(_sha_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// verificationRunInput(merge: MergeRefs | undefined, runEvidence: RunEvidence | undefined)
/// ```
pub fn verification_run_input(
    _merge_1: Option<&serde_json::Value>,
    _run_evidence_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verificationRunInput")
}

/// ```typescript
/// inspectSnapshots({ root, base, head, merge, onExceptions, runEvidence }: ReviewInputs, read: (sha: string) => Promise<Snapshot>)
/// ```
pub fn inspect_snapshots(
    _binding_1: &serde_json::Value,
    _read_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectSnapshots")
}

/// ```typescript
/// callback_105_62(sha)
/// ```
pub fn inspect_snapshots_callback_105_62(
    _sha_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_62")
}

/// ```typescript
/// callback_116_45({ exception })
/// ```
pub fn inspect_snapshots_callback_116_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_45")
}

/// ```typescript
/// evidenceText(head: UpgradeOccurrence): string
/// ```
pub fn evidence_text(_head_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "evidenceText")
}

/// ```typescript
/// verificationText(report: UpgradeReport): string[]
/// ```
pub fn verification_text(_report_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "verificationText")
}

/// ```typescript
/// renderUpgradeReview(report: UpgradeReport): string
/// ```
pub fn render_upgrade_review(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderUpgradeReview")
}
