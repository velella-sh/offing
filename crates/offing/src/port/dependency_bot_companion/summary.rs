//! Scaffold for `src/dependency-bot-companion/summary.ts`.

const SOURCE: &str = "src/dependency-bot-companion/summary.ts";

/// ```typescript
/// safe(value: string): string
/// ```
pub fn safe(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "safe")
}

/// ```typescript
/// callback_14_63(character)
/// ```
pub fn safe_callback_14_63(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_63")
}

/// ```typescript
/// bounded<T>(values: readonly T[], format: (value: T) => string): string
/// ```
pub fn bounded(
    _values_1: &[serde_json::Value],
    _format_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "bounded")
}

/// ```typescript
/// location({ location: { path, line } }: UpgradeOccurrence): string
/// ```
pub fn location(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "location")
}

/// ```typescript
/// mergeNote(merge: Report["merge"]): string
/// ```
pub fn merge_note(_merge_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "mergeNote")
}

/// ```typescript
/// renderCompanion(report: Report, details: SummaryDetails = {}): string
/// ```
pub fn render_companion(
    _report_1: &serde_json::Value,
    _details_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCompanion")
}

/// ```typescript
/// callback_53_38({ decision })
/// ```
pub fn render_companion_callback_53_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_38")
}

/// ```typescript
/// callback_57_41({ head, decision })
/// ```
pub fn render_companion_callback_57_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_41")
}

/// ```typescript
/// callback_60_53(number)
/// ```
pub fn render_companion_callback_60_53(
    _number_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_53")
}

/// ```typescript
/// appendSupplementary(lines: string[], report: Report): void
/// ```
pub fn append_supplementary(
    _lines_1: &[String],
    _report_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendSupplementary")
}

/// ```typescript
/// callback_79_56({ head, decision })
/// ```
pub fn append_supplementary_callback_79_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_56")
}

/// ```typescript
/// callback_84_60(item)
/// ```
pub fn append_supplementary_callback_84_60(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_60")
}

/// ```typescript
/// callback_89_61(item)
/// ```
pub fn append_supplementary_callback_89_61(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_61")
}

/// ```typescript
/// appendVerification(lines: string[], { verification }: Report): void
/// ```
pub fn append_verification(
    _lines_1: &[String],
    _binding_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendVerification")
}

/// ```typescript
/// callback_101_29({ upgrade, configuration, runs })
/// ```
pub fn append_verification_callback_101_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_29")
}

/// ```typescript
/// callback_103_15(item)
/// ```
pub fn append_verification_callback_101_29_callback_103_15(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_15")
}

/// ```typescript
/// callback_107_15({ job, evidence })
/// ```
pub fn append_verification_callback_101_29_callback_107_15(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_15")
}

/// ```typescript
/// callback_111_11(item)
/// ```
pub fn append_verification_callback_111_11(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_11")
}

/// ```typescript
/// describeSupport(item: NonNullable<Report["verification"]>["support"][number]): string
/// ```
pub fn describe_support(_item_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describeSupport")
}

/// ```typescript
/// callback_120_42({ trigger, configuration })
/// ```
pub fn describe_support_callback_120_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_42")
}

/// ```typescript
/// appendPatch(lines: string[], patch: string): void
/// ```
pub fn append_patch(_lines_1: &[String], _patch_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "appendPatch")
}

/// ```typescript
/// callback_128_74([run])
/// ```
pub fn append_patch_callback_128_74(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_128_74")
}
