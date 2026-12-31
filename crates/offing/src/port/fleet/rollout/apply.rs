//! Scaffold for `src/fleet/rollout/apply.ts`.

const SOURCE: &str = "src/fleet/rollout/apply.ts";

/// ```typescript
/// reason(error: unknown): string
/// ```
pub fn reason(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "reason")
}

/// ```typescript
/// authorizedRoot(checkouts: ReadonlyMap<string, string>, entry: ExecutionEntry): string
/// ```
pub fn authorized_root(
    _checkouts_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "authorizedRoot")
}

/// ```typescript
/// receiptFor(entry: ExecutionEntry, journal: Journal, create: boolean): Receipt | undefined
/// ```
pub fn receipt_for(
    _entry_1: &serde_json::Value,
    _journal_2: &serde_json::Value,
    _create_3: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "receiptFor")
}

/// ```typescript
/// callback_37_42({ repository })
/// ```
pub fn receipt_for_callback_37_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_42")
}

/// ```typescript
/// skipChange(mode: Mode, prior: Receipt | undefined, current: string | null, next: string | null): boolean
/// ```
pub fn skip_change(
    _mode_1: &serde_json::Value,
    _prior_2: Option<&serde_json::Value>,
    _current_3: Option<&str>,
    _next_4: Option<&str>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "skipChange")
}

/// ```typescript
/// changeOne(entry: ExecutionEntry, directory: string, journal: Journal, path: string, mode: Mode): Promise<void>
/// ```
pub fn change_one(
    _entry_1: &serde_json::Value,
    _directory_2: &str,
    _journal_3: &serde_json::Value,
    _path_4: &str,
    _mode_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "changeOne")
}

/// ```typescript
/// preflight(wave: ExecutionPlan["waves"][number], checkouts: ReadonlyMap<string, string>): Result | undefined
/// ```
pub fn preflight(
    _wave_1: &serde_json::Value,
    _checkouts_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "preflight")
}

/// ```typescript
/// applyWaves(plan: ExecutionPlan, checkouts: ReadonlyMap<string, string>, journal: Journal, path: string): Promise<Result>
/// ```
pub fn apply_waves(
    _plan_1: &serde_json::Value,
    _checkouts_2: &serde_json::Value,
    _journal_3: &serde_json::Value,
    _path_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "applyWaves")
}

/// ```typescript
/// rollback(plan: ExecutionPlan, checkouts: ReadonlyMap<string, string>, journal: Journal, path: string): Promise<Result>
/// ```
pub fn rollback(
    _plan_1: &serde_json::Value,
    _checkouts_2: &serde_json::Value,
    _journal_3: &serde_json::Value,
    _path_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rollback")
}

/// ```typescript
/// callback_128_38({ repositories })
/// ```
pub fn rollback_callback_128_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_38")
}

/// ```typescript
/// executeRollout(plan: ExecutionPlan, checkouts: ReadonlyMap<string, string>, path: string, mode: Mode): Promise<Result>
/// ```
pub fn execute_rollout(
    _plan_1: &serde_json::Value,
    _checkouts_2: &serde_json::Value,
    _path_3: &str,
    _mode_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "executeRollout")
}

/// ```typescript
/// callback_148_45(journal)
/// ```
pub fn execute_rollout_callback_148_45(
    _journal_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_45")
}
