//! Scaffold for `src/upgrade/publish.ts`.

const SOURCE: &str = "src/upgrade/publish.ts";

/// ```typescript
/// writeChanges(root: string, changes: readonly FileChange[]): Promise<void>
/// ```
pub fn write_changes(_root_1: &str, _changes_2: &[serde_json::Value]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeChanges")
}

/// ```typescript
/// quoted(text: string): string
/// ```
pub fn quoted(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "quoted")
}

/// ```typescript
/// renderBody({ name, version, changes, refusals, warnings, note }: UpgradePlan): string
/// ```
pub fn render_body(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderBody")
}

/// ```typescript
/// section(title: string, items: readonly string[])
/// ```
pub fn render_body_section(
    _title_1: &str,
    _items_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "section")
}

/// ```typescript
/// callback_52_68(item)
/// ```
pub fn render_body_section_callback_52_68(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_68")
}

/// ```typescript
/// callback_59_19({ path })
/// ```
pub fn render_body_callback_59_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_19")
}

/// ```typescript
/// publishableBase(target: UpgradeTarget, api: { apiUrl: string; repository: string; token: string })
/// ```
pub fn publishable_base(
    _target_1: &serde_json::Value,
    _api_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishableBase")
}

/// ```typescript
/// commitAndPush(target: UpgradeTarget, changes: readonly FileChange[], message: string, push: () => Promise<void>): Promise<void>
/// ```
pub fn commit_and_push(
    _target_1: &serde_json::Value,
    _changes_2: &[serde_json::Value],
    _message_3: &str,
    _push_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "commitAndPush")
}

/// ```typescript
/// callback_95_50({ path })
/// ```
pub fn commit_and_push_callback_95_50(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_50")
}

/// ```typescript
/// publishUpgrade(plan: UpgradePlan, target: UpgradeTarget): Promise<UpgradePullRequest>
/// ```
pub fn publish_upgrade(
    _plan_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "publishUpgrade")
}

/// ```typescript
/// callback_111_65(commit)
/// ```
pub fn publish_upgrade_callback_111_65(
    _commit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_65")
}

/// ```typescript
/// callback_116_52()
/// ```
pub fn publish_upgrade_callback_116_52() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_52")
}
