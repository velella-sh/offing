//! Scaffold for `src/action-upgrade.ts`.

const SOURCE: &str = "src/action-upgrade.ts";

/// ```typescript
/// canWrite(options: UpgradeCommentOptions): Promise<boolean>
/// ```
pub fn can_write(_options_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "canWrite")
}

/// ```typescript
/// callback_27_11()
/// ```
pub fn can_write_callback_27_11() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_11")
}

/// ```typescript
/// notes(plan: UpgradePlan): string[]
/// ```
pub fn notes(_plan_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "notes")
}

/// ```typescript
/// callback_33_32(warning)
/// ```
pub fn notes_callback_33_32(
    _warning_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_32")
}

/// ```typescript
/// callback_34_5(note)
/// ```
pub fn notes_callback_34_5(_note_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_5")
}

/// ```typescript
/// upgradeReply(options: UpgradeCommentOptions): Promise<string>
/// ```
pub fn upgrade_reply(_options_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "upgradeReply")
}
