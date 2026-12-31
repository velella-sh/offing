//! Scaffold for `src/usage/usage-results.ts`.

const SOURCE: &str = "src/usage/usage-results.ts";

/// ```typescript
/// describeAt(context: UsageContext, offset: number): Pick<SourceUsage, "location" | "excerpt">
/// ```
pub fn describe_at(
    _context_1: &serde_json::Value,
    _offset_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "describeAt")
}

/// ```typescript
/// usageAt(context: UsageContext, kind: SourceUsage["kind"], symbol: string, offset: number): SourceUsage
/// ```
pub fn usage_at(
    _context_1: &serde_json::Value,
    _kind_2: &serde_json::Value,
    _symbol_3: &str,
    _offset_4: f64,
) -> crate::StubResult<crate::types::SourceUsage> {
    crate::stub(SOURCE, "usageAt")
}

/// ```typescript
/// add(usage: SourceUsage): void
/// ```
pub fn usage_list_add(_usage_1: &crate::types::SourceUsage) -> crate::StubResult<()> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// sorted(): SourceUsage[]
/// ```
pub fn usage_list_sorted() -> crate::StubResult<Vec<crate::types::SourceUsage>> {
    crate::stub(SOURCE, "sorted")
}

/// ```typescript
/// callback_46_7(left, right)
/// ```
pub fn usage_list_sorted_callback_46_7(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_7")
}
