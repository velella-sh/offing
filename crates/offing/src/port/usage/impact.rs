//! Scaffold for `src/usage/impact.ts`.

const SOURCE: &str = "src/usage/impact.ts";

/// ```typescript
/// impactFor(usages: readonly SourceUsage[]): MigrationImpact
/// ```
pub fn impact_for(
    _usages_1: &[crate::types::SourceUsage],
) -> crate::StubResult<crate::types::MigrationImpact> {
    crate::stub(SOURCE, "impactFor")
}

/// ```typescript
/// callback_7_39(usage)
/// ```
pub fn impact_for_callback_7_39(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_7_39")
}
