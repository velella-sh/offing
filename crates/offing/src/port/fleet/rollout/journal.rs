//! Scaffold for `src/fleet/rollout/journal.ts`.

const SOURCE: &str = "src/fleet/rollout/journal.ts";

/// ```typescript
/// executionPlan(input: unknown): ExecutionPlan
/// ```
pub fn execution_plan(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "executionPlan")
}

/// ```typescript
/// digest(contents: string): string
/// ```
pub fn digest(_contents_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digest")
}

/// ```typescript
/// writeJournal(path: string, value: Journal): Promise<void>
/// ```
pub fn write_journal(_path_1: &str, _value_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeJournal")
}

/// ```typescript
/// readJournal(path: string, binding: string): Promise<Journal>
/// ```
pub fn read_journal(_path_1: &str, _binding_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readJournal")
}

/// ```typescript
/// callback_77_40(error: NodeJS.ErrnoException)
/// ```
pub fn read_journal_callback_77_40(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_40")
}

/// ```typescript
/// withJournal<T>(path: string, plan: ExecutionPlan, checkouts: ReadonlyMap<string, string>, operate: (value: Journal) => Promise<T>): Promise<T>
/// ```
pub fn with_journal(
    _path_1: &str,
    _plan_2: &serde_json::Value,
    _checkouts_3: &serde_json::Value,
    _operate_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withJournal")
}
