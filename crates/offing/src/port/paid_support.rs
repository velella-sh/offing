//! Scaffold for `src/paid-support.ts`.

const SOURCE: &str = "src/paid-support.ts";

/// ```typescript
/// withPaidSupport<T extends object>(finding: T, support: SupportEvidence): T
/// ```
pub fn with_paid_support(
    _finding_1: &serde_json::Value,
    _support_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withPaidSupport")
}

/// ```typescript
/// cachePaidSupport<T extends object>(finding: T, detection: object): T & Carrier
/// ```
pub fn cache_paid_support(
    _finding_1: &serde_json::Value,
    _detection_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cachePaidSupport")
}

/// ```typescript
/// withoutPaidSupport(finding: Finding): Finding
/// ```
pub fn without_paid_support(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "withoutPaidSupport")
}

/// ```typescript
/// declared(option: PaidSupport, declaration: SupportDeclaration): boolean
/// ```
pub fn declared(
    _option_1: &serde_json::Value,
    _declaration_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "declared")
}

/// ```typescript
/// supportName({ provider, plan }: { provider: string; plan?: string }): string
/// ```
pub fn support_name(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "supportName")
}

/// ```typescript
/// applyPaidSupport(findings: readonly Finding[], declarations: readonly SupportDeclaration[], today: string): Finding[]
/// ```
pub fn apply_paid_support(
    _findings_1: &[crate::types::Finding],
    _declarations_2: &[serde_json::Value],
    _today_3: &str,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "applyPaidSupport")
}

/// ```typescript
/// callback_71_23(finding)
/// ```
pub fn apply_paid_support_callback_71_23(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_23")
}

/// ```typescript
/// callback_75_15(option)
/// ```
pub fn apply_paid_support_callback_71_23_callback_75_15(
    _option_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_15")
}

/// ```typescript
/// callback_75_45(declaration)
/// ```
pub fn apply_paid_support_callback_71_23_callback_75_15_callback_75_45(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_45")
}

/// ```typescript
/// callback_76_13(left, right)
/// ```
pub fn apply_paid_support_callback_71_23_callback_76_13(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_13")
}
