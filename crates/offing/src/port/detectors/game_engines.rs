//! Scaffold for `src/detectors/game-engines.ts`.

const SOURCE: &str = "src/detectors/game-engines.ts";

/// ```typescript
/// judge(rules, value)
/// ```
pub fn judge(
    _rules_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judge")
}

/// ```typescript
/// declares(value)
/// ```
pub fn declares(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declares")
}

/// ```typescript
/// declares(value)
/// ```
pub fn declares_2(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declares")
}

pub mod parse_godot;

pub mod parse_unity;
