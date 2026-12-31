//! Scaffold for `src/cli-artifact-scan.ts`.

const SOURCE: &str = "src/cli-artifact-scan.ts";

/// ```typescript
/// artifactFlag(state: Gated): ArtifactFlag | undefined
/// ```
pub fn artifact_flag(_state_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "artifactFlag")
}

/// ```typescript
/// artifactScanProblem(state: Gated, flag: ArtifactFlag): string | undefined
/// ```
pub fn artifact_scan_problem(
    _state_1: &serde_json::Value,
    _flag_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "artifactScanProblem")
}

/// ```typescript
/// callback_27_55(option)
/// ```
pub fn artifact_scan_problem_callback_27_55(
    _option_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_55")
}
