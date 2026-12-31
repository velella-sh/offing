//! Scaffold for `src/kube-target.ts`.

const SOURCE: &str = "src/kube-target.ts";

/// ```typescript
/// compare(left: Release, right: Release): number
/// ```
pub fn compare(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// upperBound(comparator: string): Release | undefined
/// ```
pub fn upper_bound(_comparator_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "upperBound")
}

/// ```typescript
/// newestAllowed(constraint: string): Release | undefined
/// ```
pub fn newest_allowed(_constraint_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "newestAllowed")
}

/// ```typescript
/// callback_48_15(bound): bound is Release
/// ```
pub fn newest_allowed_callback_48_15(_bound_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_48_15")
}

/// ```typescript
/// useKubeVersionFlag(args: readonly string[]): boolean
/// ```
pub fn use_kube_version_flag(_args_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "useKubeVersionFlag")
}

/// ```typescript
/// configuredTarget(root: string, settings?: { readonly kubeVersion?: string | undefined }): Promise<Release | undefined>
/// ```
pub fn configured_target(
    _root_1: &str,
    _settings_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "configuredTarget")
}

/// ```typescript
/// callback_74_88()
/// ```
pub fn configured_target_callback_74_88() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_88")
}

/// ```typescript
/// chartTarget(root: string, directory: string): Promise<Release | undefined>
/// ```
pub fn chart_target(
    _root_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "chartTarget")
}

/// ```typescript
/// callback_84_39()
/// ```
pub fn chart_target_callback_84_39() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_39")
}

/// ```typescript
/// applyKubeTarget(root: string, findings: readonly Finding[], settings?: { readonly kubeVersion?: string | undefined }): Promise<Finding[]>
/// ```
pub fn apply_kube_target(
    _root_1: &str,
    _findings_2: &[crate::types::Finding],
    _settings_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "applyKubeTarget")
}

/// ```typescript
/// callback_99_22({ detector, summary })
/// ```
pub fn apply_kube_target_callback_99_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_22")
}

/// ```typescript
/// callback_105_18(finding)
/// ```
pub fn apply_kube_target_callback_105_18(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_18")
}

/// ```typescript
/// callback_118_26(_, index)
/// ```
pub fn apply_kube_target_callback_118_26(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_26")
}
