//! Scaffold for `src/patch-review/index.ts`.

const SOURCE: &str = "src/patch-review/index.ts";

/// ```typescript
/// reviewPatch(root: string, base: string, file: string | undefined, detectors: readonly Detector[])
/// ```
pub fn review_patch(
    _root_1: &str,
    _base_2: &str,
    _file_3: Option<&str>,
    _detectors_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reviewPatch")
}

/// ```typescript
/// verifyRepair(snapshot: string, after: Awaited<ReturnType<typeof scanRepository>>, introduced: typeof after.findings, detectors: readonly Detector[])
/// ```
pub fn verify_repair(
    _snapshot_1: &str,
    _after_2: &serde_json::Value,
    _introduced_3: &serde_json::Value,
    _detectors_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifyRepair")
}

/// ```typescript
/// callback_55_33({ diff })
/// ```
pub fn verify_repair_callback_55_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_33")
}

/// ```typescript
/// callback_60_68(finding)
/// ```
pub fn verify_repair_callback_60_68(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_68")
}

/// ```typescript
/// callback_63_80({ id })
/// ```
pub fn verify_repair_callback_63_80(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_80")
}
