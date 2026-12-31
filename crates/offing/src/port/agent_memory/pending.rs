//! Scaffold for `src/agent-memory/pending.ts`.

const SOURCE: &str = "src/agent-memory/pending.ts";

/// ```typescript
/// settleRejections(root: string, sessionId: string, rejected: readonly Finding[], scan: HookScan | undefined, options: StoreOptions = {}): Promise<string[]>
/// ```
pub fn settle_rejections(
    _root_1: &str,
    _session_id_2: &str,
    _rejected_3: &[crate::types::Finding],
    _scan_4: Option<&serde_json::Value>,
    _options_5: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "settleRejections")
}

/// ```typescript
/// fileKey(file: string): string
/// ```
pub fn settle_rejections_file_key(_file_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fileKey")
}

/// ```typescript
/// callback_35_41()
/// ```
pub fn settle_rejections_callback_35_41() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_41")
}

/// ```typescript
/// callback_48_29(finding)
/// ```
pub fn settle_rejections_callback_48_29(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_29")
}

/// ```typescript
/// callback_48_78(finding)
/// ```
pub fn settle_rejections_callback_48_78(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_78")
}

/// ```typescript
/// callback_50_37(entry)
/// ```
pub fn settle_rejections_callback_50_37(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_37")
}

/// ```typescript
/// callback_52_74()
/// ```
pub fn settle_rejections_callback_52_74() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_74")
}

/// ```typescript
/// callback_58_50(name)
/// ```
pub fn settle_rejections_callback_58_50(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_50")
}

/// ```typescript
/// callback_59_30(ruleId)
/// ```
pub fn settle_rejections_callback_59_30(
    _rule_id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_30")
}

/// ```typescript
/// callback_59_53(name)
/// ```
pub fn settle_rejections_callback_59_30_callback_59_53(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_53")
}
