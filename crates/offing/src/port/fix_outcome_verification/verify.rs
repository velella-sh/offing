//! Scaffold for `src/fix-outcome-verification/verify.ts`.

const SOURCE: &str = "src/fix-outcome-verification/verify.ts";

/// ```typescript
/// signature(scan: ScanResult): string
/// ```
pub fn signature(_scan_1: &crate::types::ScanResult) -> crate::StubResult<String> {
    crate::stub(SOURCE, "signature")
}

/// ```typescript
/// callback_23_43(finding)
/// ```
pub fn signature_callback_23_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_43")
}

/// ```typescript
/// scanPatch(root: string, patches: readonly FilePatch[], scan: Scan): Promise<ScanResult>
/// ```
pub fn scan_patch(
    _root_1: &str,
    _patches_2: &[crate::types::FilePatch],
    _scan_3: &serde_json::Value,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanPatch")
}

/// ```typescript
/// filter(source)
/// ```
pub fn scan_patch_filter(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "filter")
}

/// ```typescript
/// callback_37_73([name])
/// ```
pub fn scan_patch_callback_37_73(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_37_73")
}

/// ```typescript
/// callback_39_38()
/// ```
pub fn scan_patch_callback_39_38() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_38")
}

/// ```typescript
/// incomplete(result: ScanResult, before: ScanResult): boolean
/// ```
pub fn incomplete(
    _result_1: &crate::types::ScanResult,
    _before_2: &crate::types::ScanResult,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "incomplete")
}

/// ```typescript
/// evaluateFix(before: ScanResult, targets: readonly FixTarget[], patches: readonly FilePatch[], scan: Scan): Promise<FixEvaluation>
/// ```
pub fn evaluate_fix(
    _before_1: &crate::types::ScanResult,
    _targets_2: &[serde_json::Value],
    _patches_3: &[crate::types::FilePatch],
    _scan_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateFix")
}

/// ```typescript
/// callback_67_38(result)
/// ```
pub fn evaluate_fix_callback_67_38(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_38")
}
