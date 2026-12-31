//! Scaffold for `src/release-gate/inputs.ts`.

const SOURCE: &str = "src/release-gate/inputs.ts";

/// ```typescript
/// observation(component: string, detector: string, location: SourceLocation, rule: RuleDetails): LifecycleObservation
/// ```
pub fn observation(
    _component_1: &str,
    _detector_2: &str,
    _location_3: &crate::types::SourceLocation,
    _rule_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "observation")
}

/// ```typescript
/// callback_45_33({ url })
/// ```
pub fn observation_callback_45_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_33")
}

/// ```typescript
/// scanFinding(finding: Finding, activeRules: ReadonlyMap<string, RegistryV2Rule>): LifecycleObservation
/// ```
pub fn scan_finding(
    _finding_1: &crate::types::Finding,
    _active_rules_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanFinding")
}

/// ```typescript
/// repositoryObservations(result: ScanResult, asOf: string): Promise<LifecycleObservation[]>
/// ```
pub fn repository_observations(
    _result_1: &crate::types::ScanResult,
    _as_of_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryObservations")
}

/// ```typescript
/// callback_62_54(rule)
/// ```
pub fn repository_observations_callback_62_54(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_54")
}

/// ```typescript
/// callback_65_22(prediction)
/// ```
pub fn repository_observations_callback_65_22(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_22")
}

/// ```typescript
/// callback_66_28(finding)
/// ```
pub fn repository_observations_callback_66_28(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_28")
}

/// ```typescript
/// callback_67_52({ component, detector, location })
/// ```
pub fn repository_observations_callback_67_52(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_52")
}

/// ```typescript
/// sbomObservations(file: string, root: string, workspaceOnly = false): Promise<LifecycleObservation[]>
/// ```
pub fn sbom_observations(
    _file_1: &str,
    _root_2: &str,
    _workspace_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "sbomObservations")
}

/// ```typescript
/// onMissingPurl(component, jsonPointer)
/// ```
pub fn sbom_observations_on_missing_purl(
    _component_1: &serde_json::Value,
    _json_pointer_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onMissingPurl")
}

/// ```typescript
/// onComponent({ version, findings, location: jsonPointer }, purl, owner, format, ebbPredictions)
/// ```
pub fn sbom_observations_on_component(
    _binding_1: &serde_json::Value,
    _purl_2: &serde_json::Value,
    _owner_3: &serde_json::Value,
    _format_4: &serde_json::Value,
    _ebb_predictions_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onComponent")
}

/// ```typescript
/// callback_92_37({ event, deadline })
/// ```
pub fn sbom_observations_on_component_callback_92_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_37")
}

/// ```typescript
/// callback_98_32({ status, purl, version, location: jsonPointer, findings })
/// ```
pub fn sbom_observations_callback_98_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_32")
}

/// ```typescript
/// callback_103_25(finding)
/// ```
pub fn sbom_observations_callback_98_32_callback_103_25(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_25")
}

/// ```typescript
/// missingPath(path: string): Promise<boolean>
/// ```
pub fn missing_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "missingPath")
}

/// ```typescript
/// releaseInput(target: string): Promise<GateInput>
/// ```
pub fn release_input(_target_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releaseInput")
}

/// ```typescript
/// verifyRef(root: string, ref: string): string
/// ```
pub fn verify_ref(_root_1: &str, _ts_ref_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "verifyRef")
}

/// ```typescript
/// verifyTag(root: string, tag: string): string
/// ```
pub fn verify_tag(_root_1: &str, _tag_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "verifyTag")
}

/// ```typescript
/// localExceptions(root: string, window: GateWindow): Promise<readonly PolicyException[]>
/// ```
pub fn local_exceptions(
    _root_1: &str,
    _window_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::PolicyException>> {
    crate::stub(SOURCE, "localExceptions")
}

/// ```typescript
/// evaluateTree(root: string, input: GateInput, window: GateWindow): Promise<GateDecision>
/// ```
pub fn evaluate_tree(
    _root_1: &str,
    _input_2: &serde_json::Value,
    _window_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateTree")
}

/// ```typescript
/// snapshotTree(cwd: string, commit: string, directory: string): Promise<string>
/// ```
pub fn snapshot_tree(
    _cwd_1: &str,
    _commit_2: &str,
    _directory_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "snapshotTree")
}

/// ```typescript
/// evaluateRepository(input: GateInput, window: GateWindow, cwd: string, commit?: string): Promise<GateDecision>
/// ```
pub fn evaluate_repository(
    _input_1: &serde_json::Value,
    _window_2: &serde_json::Value,
    _cwd_3: &str,
    _commit_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluateRepository")
}
