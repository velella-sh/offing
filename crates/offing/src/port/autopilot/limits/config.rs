//! Scaffold for `src/autopilot/limits/config.ts`.

const SOURCE: &str = "src/autopilot/limits/config.ts";

/// ```typescript
/// isAutopilotPath(path: string): boolean
/// ```
pub fn is_autopilot_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAutopilotPath")
}

/// ```typescript
/// callback_47_21(character)
/// ```
pub fn is_autopilot_path_callback_47_21(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_21")
}

/// ```typescript
/// callback_48_27(part)
/// ```
pub fn is_autopilot_path_callback_48_27(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_27")
}

/// ```typescript
/// invalid(location: string): never
/// ```
pub fn invalid(_location_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invalid")
}

/// ```typescript
/// section<T extends object>(value: unknown, keys: readonly (keyof T)[], location: string): Partial<T>
/// ```
pub fn section(
    _value_1: &serde_json::Value,
    _keys_2: &[serde_json::Value],
    _location_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "section")
}

/// ```typescript
/// callback_59_31(key)
/// ```
pub fn section_callback_59_31(_key_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_31")
}

/// ```typescript
/// callback_59_51(allowed)
/// ```
pub fn section_callback_59_31_callback_59_51(
    _allowed_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_51")
}

/// ```typescript
/// limit(value: unknown, defaultValue: number, max: number, location: string, min = 1): number
/// ```
pub fn limit(
    _value_1: &serde_json::Value,
    _default_value_2: f64,
    _max_3: f64,
    _location_4: &str,
    _min_5: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "limit")
}

/// ```typescript
/// limits(value: unknown, defaults: Limits, location: string): Limits
/// ```
pub fn limits(
    _value_1: &serde_json::Value,
    _defaults_2: &serde_json::Value,
    _location_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "limits")
}

/// ```typescript
/// list(value: unknown, valid: (entry: string) => boolean, location: string): string[]
/// ```
pub fn list(
    _value_1: &serde_json::Value,
    _valid_2: &serde_json::Value,
    _location_3: &str,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// callback_81_20(entry: unknown)
/// ```
pub fn list_callback_81_20(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_20")
}

/// ```typescript
/// testCommands(value: unknown): AutopilotConfig["tests"]
/// ```
pub fn test_commands(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "testCommands")
}

/// ```typescript
/// callback_90_20(command: unknown): [string, ...string[]]
/// ```
pub fn test_commands_callback_90_20(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_20")
}

/// ```typescript
/// callback_91_49(arg)
/// ```
pub fn test_commands_callback_90_20_callback_91_49(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_49")
}

/// ```typescript
/// parseAutopilotConfig(value: unknown): AutopilotConfig
/// ```
pub fn parse_autopilot_config(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAutopilotConfig")
}

/// ```typescript
/// callback_127_7(name)
/// ```
pub fn parse_autopilot_config_callback_127_7(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_7")
}
