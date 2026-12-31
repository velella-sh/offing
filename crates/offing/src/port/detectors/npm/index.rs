//! Scaffold for `src/detectors/npm/index.ts`.

const SOURCE: &str = "src/detectors/npm/index.ts";

/// ```typescript
/// unclassifiedFromUsageSkips(skips: readonly string[]): DetectorUnclassifiedReference[]
/// ```
pub fn unclassified_from_usage_skips(
    _skips_1: &[String],
) -> crate::StubResult<Vec<crate::types::DetectorUnclassifiedReference>> {
    crate::stub(SOURCE, "unclassifiedFromUsageSkips")
}

/// ```typescript
/// callback_19_20(detail)
/// ```
pub fn unclassified_from_usage_skips_callback_19_20(
    _detail_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_20")
}

/// ```typescript
/// scanRuntimePinsOnly(root: string): Promise<DetectorAnalysis>
/// ```
pub fn scan_runtime_pins_only(_root_1: &str) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "scanRuntimePinsOnly")
}

/// ```typescript
/// npmRuntimeFindings(root: string, hasRoot: boolean, projects: readonly NpmProject[], rules: Awaited<ReturnType<typeof loadNodeRules>>, unclassified: DetectorUnclassifiedReference[]): Promise<DetectorFinding[]>
/// ```
pub fn npm_runtime_findings(
    _root_1: &str,
    _has_root_2: bool,
    _projects_3: &[serde_json::Value],
    _rules_4: &serde_json::Value,
    _unclassified_5: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "npmRuntimeFindings")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn npm_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn npm_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// analyzeManifests(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn npm_detector_analyze_manifests(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyzeManifests")
}

/// ```typescript
/// callback_146_60(project)
/// ```
pub fn npm_detector_analyze_manifests_callback_146_60(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_60")
}

/// ```typescript
/// callback_148_50(item)
/// ```
pub fn npm_detector_analyze_manifests_callback_148_50(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_50")
}

/// ```typescript
/// callback_152_24(rule)
/// ```
pub fn npm_detector_analyze_manifests_callback_152_24(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_24")
}

/// ```typescript
/// callback_156_52(analysis)
/// ```
pub fn npm_detector_analyze_manifests_callback_156_52(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_52")
}

/// ```typescript
/// callback_157_45(project)
/// ```
pub fn npm_detector_analyze_manifests_callback_157_45(
    _project_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_45")
}
