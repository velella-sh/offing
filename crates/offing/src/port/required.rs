//! Scaffold for `src/required.ts`.

const SOURCE: &str = "src/required.ts";

/// ```typescript
/// required<T>(value: T | undefined, what: string): T
/// ```
pub fn required(
    _value_1: Option<&serde_json::Value>,
    _what_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "required")
}
