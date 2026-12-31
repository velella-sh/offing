//! Scaffold for `src/image-scan/index.ts`.

const SOURCE: &str = "src/image-scan/index.ts";

/// ```typescript
/// lifecycleChecker()
/// ```
pub fn lifecycle_checker() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lifecycleChecker")
}

/// ```typescript
/// evaluate(component: Observation, check: Awaited<ReturnType<typeof lifecycleChecker>>): { status: ImageComponent["status"]; findings: Finding[] }
/// ```
pub fn evaluate(
    _component_1: &serde_json::Value,
    _check_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluate")
}

/// ```typescript
/// callback_35_11({ ruleId, title, summary, severity, sources, deadline, replacement, migration })
/// ```
pub fn evaluate_callback_35_11(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_11")
}

/// ```typescript
/// scanImage(input: ImageInput, root = process.cwd(), workspaceOnly = false): Promise<ScanResult>
/// ```
pub fn scan_image(
    _input_1: &serde_json::Value,
    _root_2: Option<&serde_json::Value>,
    _workspace_only_3: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scanImage")
}

/// ```typescript
/// callback_63_51(component)
/// ```
pub fn scan_image_callback_63_51(
    _component_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_51")
}

/// ```typescript
/// callback_78_45({ location })
/// ```
pub fn scan_image_callback_78_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_45")
}
