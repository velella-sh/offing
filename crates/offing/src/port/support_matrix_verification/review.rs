//! Scaffold for `src/support-matrix-verification/review.ts`.

const SOURCE: &str = "src/support-matrix-verification/review.ts";

/// ```typescript
/// scopeKey({ runtime, workspace, version }: Scope): string
/// ```
pub fn scope_key(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "scopeKey")
}

/// ```typescript
/// sources(scope: Scope, declarations: readonly SupportDeclaration[]): SupportDeclaration[]
/// ```
pub fn sources(
    _scope_1: &serde_json::Value,
    _declarations_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sources")
}

/// ```typescript
/// callback_32_5({ runtime, workspace, source, value })
/// ```
pub fn sources_callback_32_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_5")
}

/// ```typescript
/// evidenceFor(scope: Scope, snapshot: Snapshot): { rows: CoverageRow[]; declarations: SupportDeclaration[]; support: SupportStatus }
/// ```
pub fn evidence_for(
    _scope_1: &serde_json::Value,
    _snapshot_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evidenceFor")
}

/// ```typescript
/// callback_48_46(row)
/// ```
pub fn evidence_for_callback_48_46(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_46")
}

/// ```typescript
/// reasonFor(previous: SupportStatus, current: SupportStatus, wasCovered: boolean, uncertain: boolean): SupportCoverageReview["reason"] | undefined
/// ```
pub fn reason_for(
    _previous_1: &serde_json::Value,
    _current_2: &serde_json::Value,
    _was_covered_3: bool,
    _uncertain_4: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "reasonFor")
}

/// ```typescript
/// reviewScope(scope: Scope, before: Snapshot, after: Snapshot): SupportCoverageReview[]
/// ```
pub fn review_scope(
    _scope_1: &serde_json::Value,
    _before_2: &serde_json::Value,
    _after_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "reviewScope")
}

/// ```typescript
/// callback_73_23(row)
/// ```
pub fn review_scope_callback_73_23(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_23")
}

/// ```typescript
/// callback_73_72({ trigger })
/// ```
pub fn review_scope_callback_73_72(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_72")
}

/// ```typescript
/// callback_76_39(trigger)
/// ```
pub fn review_scope_callback_76_39(
    _trigger_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_39")
}

/// ```typescript
/// callback_77_39(row)
/// ```
pub fn review_scope_callback_76_39_callback_77_39(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_39")
}

/// ```typescript
/// callback_79_36(row)
/// ```
pub fn review_scope_callback_76_39_callback_79_36(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_36")
}

/// ```typescript
/// callback_80_49(gap)
/// ```
pub fn review_scope_callback_76_39_callback_80_49(
    _gap_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_49")
}

/// ```typescript
/// callback_81_43(row)
/// ```
pub fn review_scope_callback_76_39_callback_81_43(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_43")
}

/// ```typescript
/// callback_85_9({ source, runtime, workspace })
/// ```
pub fn review_scope_callback_76_39_callback_85_9(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_9")
}

/// ```typescript
/// reviewSupportCoverage(before: Snapshot, after: Snapshot): SupportCoverageReview[]
/// ```
pub fn review_support_coverage(
    _before_1: &serde_json::Value,
    _after_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "reviewSupportCoverage")
}

/// ```typescript
/// callback_124_11([left], [right])
/// ```
pub fn review_support_coverage_callback_124_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_124_11")
}

/// ```typescript
/// callback_125_14([, scope])
/// ```
pub fn review_support_coverage_callback_125_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_14")
}
