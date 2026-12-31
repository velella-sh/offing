//! Scaffold for `src/detectors/python/script-block.ts`.

const SOURCE: &str = "src/detectors/python/script-block.ts";

/// ```typescript
/// scriptBlock(source: string): ScriptLine[] | undefined
/// ```
pub fn script_block(_source_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "scriptBlock")
}

/// ```typescript
/// callback_13_40(line)
/// ```
pub fn script_block_callback_13_40(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_40")
}

/// ```typescript
/// callback_25_39(line, offset)
/// ```
pub fn script_block_callback_25_39(
    _line_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_39")
}

/// ```typescript
/// scriptToml(block: readonly ScriptLine[]): string
/// ```
pub fn script_toml(_block_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scriptToml")
}

/// ```typescript
/// callback_39_28(line)
/// ```
pub fn script_toml_callback_39_28(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_28")
}
