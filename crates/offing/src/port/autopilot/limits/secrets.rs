//! Scaffold for `src/autopilot/limits/secrets.ts`.

const SOURCE: &str = "src/autopilot/limits/secrets.ts";

/// ```typescript
/// secretRanges(text: string, values: readonly string[]): Array<[number, number]>
/// ```
pub fn secret_ranges(
    _text_1: &str,
    _values_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "secretRanges")
}

/// ```typescript
/// redact(text: string, values: readonly string[]): string
/// ```
pub fn redact(_text_1: &str, _values_2: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "redact")
}

/// ```typescript
/// callback_36_62([a], [b])
/// ```
pub fn redact_callback_36_62(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_62")
}

/// ```typescript
/// childEnvironments(source: NodeJS.ProcessEnv, driver: AutopilotDriver, secretEnv: readonly string[])
/// ```
pub fn child_environments(
    _source_1: &serde_json::Value,
    _driver_2: &serde_json::Value,
    _secret_env_3: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "childEnvironments")
}

/// ```typescript
/// callback_45_40(name)
/// ```
pub fn child_environments_callback_45_40(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_40")
}

/// ```typescript
/// containsSecret(text: string)
/// ```
pub fn child_environments_contains_secret(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "containsSecret")
}

/// ```typescript
/// callback_63_21(pattern)
/// ```
pub fn child_environments_contains_secret_callback_63_21(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_21")
}

/// ```typescript
/// callback_63_78(value)
/// ```
pub fn child_environments_contains_secret_callback_63_78(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_78")
}

/// ```typescript
/// redact(text: string)
/// ```
pub fn child_environments_redact(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "redact")
}
