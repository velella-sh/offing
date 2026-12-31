//! Scaffold for `src/config-action.ts`.

const SOURCE: &str = "src/config-action.ts";

/// ```typescript
/// text(value: unknown): value is string
/// ```
pub fn text(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "text")
}

/// ```typescript
/// read(kind: Kind, value: unknown): string | undefined
/// ```
pub fn read(
    _kind_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// parseActionKey(value: unknown, invalid: (message: string) => never)
/// ```
pub fn parse_action_key(
    _value_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseActionKey")
}

/// ```typescript
/// parseActionSettings(value: unknown, fail: (message: string) => never): Record<string, string>
/// ```
pub fn parse_action_settings(
    _value_1: &serde_json::Value,
    _fail_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseActionSettings")
}

/// ```typescript
/// callback_53_31([name, raw])
/// ```
pub fn parse_action_settings_callback_53_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_31")
}
