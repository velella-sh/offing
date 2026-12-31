//! Scaffold for `src/offing-error.ts`.

const SOURCE: &str = "src/offing-error.ts";

/// ```typescript
/// failureClassOf(code: ErrorCode): FailureClass
/// ```
pub fn failure_class_of(_code_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "failureClassOf")
}

/// ```typescript
/// new(code: ErrorCode, message: string)
/// ```
pub fn offing_error_new(
    _code_1: &serde_json::Value,
    _message_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// kind(): FailureClass
/// ```
pub fn offing_error_kind() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "kind")
}

/// ```typescript
/// classifyError(error: unknown): {
///   code: ErrorCode;
///   kind: FailureClass;
/// }
/// ```
pub fn classify_error(_error_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyError")
}
