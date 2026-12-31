//! Scaffold for `src/commands/drivers.ts`.

const SOURCE: &str = "src/commands/drivers.ts";

/// ```typescript
/// initVendorRepo(worktree: string): Promise<void>
/// ```
pub fn init_vendor_repo(_worktree_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "initVendorRepo")
}

/// ```typescript
/// replayCase(input: CheckInput, kind: string)
/// ```
pub fn replay_case(
    _input_1: &serde_json::Value,
    _kind_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replayCase")
}

/// ```typescript
/// driverTest(target: string): CheckCallback
/// ```
pub fn driver_test(_target_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "driverTest")
}

/// ```typescript
/// callback_63_12(input)
/// ```
pub fn driver_test_callback_63_12(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_12")
}

/// ```typescript
/// callback_65_10(input)
/// ```
pub fn driver_test_callback_65_10(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_10")
}

/// ```typescript
/// isConformance(value: unknown): value is { checkDriver: (run: CheckCallback) => Promise<string> }
/// ```
pub fn is_conformance(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isConformance")
}

/// ```typescript
/// run(args, ctx)
/// ```
pub fn run(
    _args_1: &serde_json::Value,
    _ctx_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}
