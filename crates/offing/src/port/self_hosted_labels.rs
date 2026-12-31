//! Scaffold for `src/self-hosted-labels.ts`.

const SOURCE: &str = "src/self-hosted-labels.ts";

/// ```typescript
/// isRunner({ ruleId }: Finding): boolean
/// ```
pub fn is_runner(_binding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRunner")
}

/// ```typescript
/// applySelfHostedLabels(root: string, findings: readonly Finding[], settings?: { readonly selfHostedLabels?: readonly string[] | undefined }): Promise<Finding[]>
/// ```
pub fn apply_self_hosted_labels(
    _root_1: &str,
    _findings_2: &[crate::types::Finding],
    _settings_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "applySelfHostedLabels")
}

/// ```typescript
/// callback_26_60()
/// ```
pub fn apply_self_hosted_labels_callback_26_60() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_60")
}

/// ```typescript
/// callback_27_58(label)
/// ```
pub fn apply_self_hosted_labels_callback_27_58(
    _label_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_58")
}

/// ```typescript
/// callback_32_42({ location })
/// ```
pub fn apply_self_hosted_labels_callback_32_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_42")
}

/// ```typescript
/// callback_38_5(finding)
/// ```
pub fn apply_self_hosted_labels_callback_38_5(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_5")
}
