//! Scaffold for `src/migration-prompt.ts`.

const SOURCE: &str = "src/migration-prompt.ts";

/// ```typescript
/// renderMigrationPrompt(packet: MigrationPacket, repositoryPath: string, redact: (text: string) => string = (text) => text): string
/// ```
pub fn render_migration_prompt(
    _packet_1: &serde_json::Value,
    _repository_path_2: &str,
    _redact_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderMigrationPrompt")
}

/// ```typescript
/// callback_13_38(text)
/// ```
pub fn render_migration_prompt_callback_13_38(
    _text_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_38")
}

/// ```typescript
/// callback_22_25(step, index)
/// ```
pub fn render_migration_prompt_callback_22_25(
    _step_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_25")
}

/// ```typescript
/// callback_30_28(_key, value: unknown)
/// ```
pub fn render_migration_prompt_callback_30_28(
    _key_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_28")
}
