//! Scaffold for `src/usage/call-matching.ts`.

const SOURCE: &str = "src/usage/call-matching.ts";

/// ```typescript
/// rustHead(target: string): string
/// ```
pub fn rust_head(_target_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rustHead")
}

/// ```typescript
/// dottedPattern(value: string): string
/// ```
pub fn dotted_pattern(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "dottedPattern")
}

/// ```typescript
/// rustPathPattern(value: string): string
/// ```
pub fn rust_path_pattern(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rustPathPattern")
}

/// ```typescript
/// matchSwiftCalls(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_swift_calls(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchSwiftCalls")
}

/// ```typescript
/// callback_40_51(left, right)
/// ```
pub fn match_swift_calls_callback_40_51(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_51")
}

/// ```typescript
/// matchRustQualifiedCalls(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_rust_qualified_calls(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchRustQualifiedCalls")
}

/// ```typescript
/// matchCsharpCalls(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_csharp_calls(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchCsharpCalls")
}

/// ```typescript
/// callback_68_38(candidate)
/// ```
pub fn match_csharp_calls_callback_68_38(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_38")
}

/// ```typescript
/// matchPhpCalls(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_php_calls(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchPhpCalls")
}

/// ```typescript
/// callback_88_31(form)
/// ```
pub fn match_php_calls_callback_88_31(
    _form_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_31")
}

/// ```typescript
/// callback_89_70()
/// ```
pub fn match_php_calls_callback_89_70() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_70")
}

/// ```typescript
/// matchRubyCalls(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_ruby_calls(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchRubyCalls")
}

/// ```typescript
/// callback_100_31(parts)
/// ```
pub fn match_ruby_calls_callback_100_31(
    _parts_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_31")
}

/// ```typescript
/// callback_101_71()
/// ```
pub fn match_ruby_calls_callback_101_71() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_71")
}

/// ```typescript
/// callback_103_14(parts)
/// ```
pub fn match_ruby_calls_callback_101_71_callback_103_14(
    _parts_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_14")
}

/// ```typescript
/// callback_103_35(part)
/// ```
pub fn match_ruby_calls_callback_101_71_callback_103_14_callback_103_35(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_35")
}

/// ```typescript
/// callableExpression(binding: Binding, target: string, language: SourceLanguage): string | undefined
/// ```
pub fn callable_expression(
    _binding_1: &serde_json::Value,
    _target_2: &str,
    _language_3: &crate::types::SourceLanguage,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "callableExpression")
}

/// ```typescript
/// callPattern(callable: string, language: SourceLanguage): RegExp
/// ```
pub fn call_pattern(
    _callable_1: &str,
    _language_2: &crate::types::SourceLanguage,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callPattern")
}

/// ```typescript
/// matchBindingCalls(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_binding_calls(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchBindingCalls")
}

/// ```typescript
/// matchCallUsage(scan: FileScan, contractId: string, matcher: CallUsageMatcher): void
/// ```
pub fn match_call_usage(
    _scan_1: &serde_json::Value,
    _contract_id_2: &str,
    _matcher_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "matchCallUsage")
}
