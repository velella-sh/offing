//! Scaffold for `src/upgrade/index.ts`.

const SOURCE: &str = "src/upgrade/index.ts";

/// ```typescript
/// parseUpgradeTarget(text: string): UpgradeTarget | undefined
/// ```
pub fn parse_upgrade_target(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseUpgradeTarget")
}

/// ```typescript
/// checkUpgrade(root: string, target: UpgradeTarget, analyzers: readonly UpgradeAnalyzer[] = upgradeAnalyzers, asOf?: string): Promise<UpgradeReport>
/// ```
pub fn check_upgrade(
    _root_1: &str,
    _target_2: &serde_json::Value,
    _analyzers_3: Option<&[serde_json::Value]>,
    _as_of_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkUpgrade")
}

/// ```typescript
/// callback_58_5(a, b)
/// ```
pub fn check_upgrade_callback_58_5(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_5")
}

/// ```typescript
/// callback_66_31(issue)
/// ```
pub fn check_upgrade_callback_66_31(
    _issue_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_31")
}
