//! Scaffold for `src/upgrade/paths-support.ts`.

const SOURCE: &str = "src/upgrade/paths-support.ts";

/// ```typescript
/// classifySupport(domains: readonly Domain[], shared: TupleContext["shared"]): Map<string, SupportOptimizerUnknown>
/// ```
pub fn classify_support(
    _domains_1: &[serde_json::Value],
    _shared_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifySupport")
}

/// ```typescript
/// callback_40_29({ purl, versions, component })
/// ```
pub fn classify_support_callback_40_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_29")
}

/// ```typescript
/// callback_46_41(entry)
/// ```
pub fn classify_support_callback_46_41(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_41")
}

/// ```typescript
/// supportSources(context: TupleContext, purl: string, version: string): UpgradePathSource[]
/// ```
pub fn support_sources(
    _context_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "supportSources")
}

/// ```typescript
/// callback_52_72(entry)
/// ```
pub fn support_sources_callback_52_72(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_72")
}

/// ```typescript
/// callback_54_66({ url, title, accessedAt })
/// ```
pub fn support_sources_callback_54_66(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_66")
}

/// ```typescript
/// blockerReason(entry: SupportOptimizerUnknown): UpgradePathBlockerReason
/// ```
pub fn blocker_reason(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blockerReason")
}

/// ```typescript
/// supportAllows(context: TupleContext, tuple: readonly string[]): boolean
/// ```
pub fn support_allows(
    _context_1: &serde_json::Value,
    _tuple_2: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "supportAllows")
}

/// ```typescript
/// callback_70_27(domain, index)
/// ```
pub fn support_allows_callback_70_27(
    _domain_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_27")
}

/// ```typescript
/// selectedRows(context: TupleContext, reader: ReturnType<typeof createCompatibilityReader>, subject: string, version: string): CompatibilityRow[]
/// ```
pub fn selected_rows(
    _context_1: &serde_json::Value,
    _reader_2: &serde_json::Value,
    _subject_3: &str,
    _version_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "selectedRows")
}

/// ```typescript
/// callback_105_7(row)
/// ```
pub fn selected_rows_callback_105_7(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_7")
}

/// ```typescript
/// callback_107_34(row)
/// ```
pub fn selected_rows_callback_107_34(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_34")
}

/// ```typescript
/// explainRow(context: TupleContext, verdict: Verdict, subject: string, subjectVersion: string, row: CompatibilityRow): void
/// ```
pub fn explain_row(
    _context_1: &serde_json::Value,
    _verdict_2: &serde_json::Value,
    _subject_3: &str,
    _subject_version_4: &str,
    _row_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "explainRow")
}

/// ```typescript
/// callback_119_38(requirement)
/// ```
pub fn explain_row_callback_119_38(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_38")
}

/// ```typescript
/// callback_123_76(r)
/// ```
pub fn explain_row_callback_123_76(
    _r_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_76")
}

/// ```typescript
/// evaluateTuple(context: TupleContext, reader: ReturnType<typeof createCompatibilityReader>, tuple: readonly string[]): UpgradePathEvidence[] | null
/// ```
pub fn evaluate_tuple(
    _context_1: &serde_json::Value,
    _reader_2: &serde_json::Value,
    _tuple_3: &[String],
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "evaluateTuple")
}

/// ```typescript
/// callback_148_37({ purl }, index)
/// ```
pub fn evaluate_tuple_callback_148_37(
    _binding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_37")
}

/// ```typescript
/// callback_155_43(domain, index)
/// ```
pub fn evaluate_tuple_callback_155_43(
    _domain_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_43")
}

/// ```typescript
/// compatibilityChecker(context: TupleContext)
/// ```
pub fn compatibility_checker(
    _context_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compatibilityChecker")
}

/// ```typescript
/// callback_179_10(tuple: readonly string[]): UpgradePathEvidence[] | null
/// ```
pub fn compatibility_checker_callback_179_10(
    _tuple_1: &[String],
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "callback_179_10")
}
