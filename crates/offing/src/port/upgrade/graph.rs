//! Scaffold for `src/upgrade/graph.ts`.

const SOURCE: &str = "src/upgrade/graph.ts";

/// ```typescript
/// importCompatibility(specifier: string): Promise<unknown>
/// ```
pub fn import_compatibility(_specifier_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "importCompatibility")
}

/// ```typescript
/// isFirstSupporting(value: unknown): value is FirstSupporting
/// ```
pub fn is_first_supporting(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFirstSupporting")
}

/// ```typescript
/// loadFirstSupporting(specifier: string): Promise<FirstSupporting | undefined>
/// ```
pub fn load_first_supporting(_specifier_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "loadFirstSupporting")
}

/// ```typescript
/// dependencyPurl(issue: UpgradeIssue): string | undefined
/// ```
pub fn dependency_purl(_issue_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dependencyPurl")
}

/// ```typescript
/// firstSupportingRelease(issue: UpgradeIssue, target: UpgradeTarget, firstSupporting: FirstSupporting | undefined): Promise<string>
/// ```
pub fn first_supporting_release(
    _issue_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _first_supporting_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "firstSupportingRelease")
}

/// ```typescript
/// blocker(issue: UpgradeIssue, firstSupported: string): UpgradeBlocker
/// ```
pub fn blocker(
    _issue_1: &serde_json::Value,
    _first_supported_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blocker")
}

/// ```typescript
/// compareBlockers(left: UpgradeBlocker, right: UpgradeBlocker): number
/// ```
pub fn compare_blockers(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareBlockers")
}

/// ```typescript
/// buildBlockerGraph(report: UpgradeReport, compatibilityModule = "@velella/ebb/compat"): Promise<UpgradeGraph>
/// ```
pub fn build_blocker_graph(
    _report_1: &serde_json::Value,
    _compatibility_module_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildBlockerGraph")
}

/// ```typescript
/// callback_115_39(issue)
/// ```
pub fn build_blocker_graph_callback_115_39(
    _issue_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_39")
}

/// ```typescript
/// callback_118_16(issue)
/// ```
pub fn build_blocker_graph_callback_118_16(
    _issue_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_16")
}

/// ```typescript
/// callback_131_34([dependency, entries])
/// ```
pub fn build_blocker_graph_callback_131_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_34")
}

/// ```typescript
/// callback_136_14(left, right)
/// ```
pub fn build_blocker_graph_callback_136_14(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_14")
}
