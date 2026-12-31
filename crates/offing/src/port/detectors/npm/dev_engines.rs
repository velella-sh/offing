//! Scaffold for `src/detectors/npm/dev-engines.ts`.

const SOURCE: &str = "src/detectors/npm/dev-engines.ts";

/// ```typescript
/// devEngineEntries(contents: string, section: "runtime" | "packageManager"): DevEngine[]
/// ```
pub fn dev_engine_entries(
    _contents_1: &str,
    _section_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "devEngineEntries")
}

/// ```typescript
/// callback_22_26(entry)
/// ```
pub fn dev_engine_entries_callback_22_26(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_26")
}

/// ```typescript
/// bunPackageManager(contents: string): DevEngine[]
/// ```
pub fn bun_package_manager(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "bunPackageManager")
}

/// ```typescript
/// otherDevEngineFindings(path: string, contents: string, unclassified: DetectorUnclassifiedReference[]): Promise<DetectorFinding[]>
/// ```
pub fn other_dev_engine_findings(
    _path_1: &str,
    _contents_2: &str,
    _unclassified_3: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "otherDevEngineFindings")
}

/// ```typescript
/// callback_51_65({ name })
/// ```
pub fn other_dev_engine_findings_callback_51_65(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_65")
}

/// ```typescript
/// callback_54_21(entry)
/// ```
pub fn other_dev_engine_findings_callback_54_21(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_21")
}

/// ```typescript
/// callback_55_21(entry)
/// ```
pub fn other_dev_engine_findings_callback_55_21(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_21")
}

/// ```typescript
/// callback_56_40(entry)
/// ```
pub fn other_dev_engine_findings_callback_56_40(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_40")
}

/// ```typescript
/// callback_59_30({ name })
/// ```
pub fn other_dev_engine_findings_callback_59_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_30")
}

/// ```typescript
/// callback_64_37(rule)
/// ```
pub fn other_dev_engine_findings_callback_64_37(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_37")
}

/// ```typescript
/// callback_70_34(candidate)
/// ```
pub fn other_dev_engine_findings_callback_70_34(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_34")
}
