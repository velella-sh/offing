//! Scaffold for `src/sdk.ts`.

const SOURCE: &str = "src/sdk.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn detector_compatibility_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// isNonEmptyString(value: unknown): value is string
/// ```
pub fn is_non_empty_string(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNonEmptyString")
}

/// ```typescript
/// isDeprecationRule(value: unknown): value is DeprecationRule
/// ```
pub fn is_deprecation_rule(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDeprecationRule")
}

/// ```typescript
/// callback_122_5(source)
/// ```
pub fn is_deprecation_rule_callback_122_5(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_5")
}

/// ```typescript
/// assertDetectorCompatible(value: unknown): asserts value is Detector
/// ```
pub fn assert_detector_compatible(_value_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertDetectorCompatible")
}

/// ```typescript
/// defineDetector<const Adapter extends Detector>(adapter: Adapter): Adapter
/// ```
pub fn define_detector(_adapter_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "defineDetector")
}
