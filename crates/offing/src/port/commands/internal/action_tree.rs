//! Scaffold for `src/commands/internal/action-tree.ts`.

const SOURCE: &str = "src/commands/internal/action-tree.ts";

/// ```typescript
/// actionTreeRejection(state: Prepared): string | undefined
/// ```
pub fn action_tree_rejection(_state_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "actionTreeRejection")
}

/// ```typescript
/// callback_11_67(flag)
/// ```
pub fn action_tree_rejection_callback_11_67(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_11_67")
}

/// ```typescript
/// scanCheckout(state: Gated): Promise<ScanResult>
/// ```
pub fn scan_checkout(_state_1: &serde_json::Value) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanCheckout")
}

/// ```typescript
/// withIncompatibilities(state: Gated, result: ScanResult): Promise<ScanResult>
/// ```
pub fn with_incompatibilities(
    _state_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "withIncompatibilities")
}
