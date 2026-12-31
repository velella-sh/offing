//! Scaffold for `src/fleet/rollout/template.ts`.

const SOURCE: &str = "src/fleet/rollout/template.ts";

/// ```typescript
/// compatible(source: string): boolean
/// ```
pub fn compatible(_source_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "compatible")
}

/// ```typescript
/// callback_12_53({ uses })
/// ```
pub fn compatible_callback_12_53(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_53")
}

/// ```typescript
/// callback_18_62(key)
/// ```
pub fn compatible_callback_18_62(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_62")
}

/// ```typescript
/// assertPinnedTemplate(host: FleetHost, template: SharedWorkflow): Promise<void>
/// ```
pub fn assert_pinned_template(
    _host_1: &serde_json::Value,
    _template_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertPinnedTemplate")
}

/// ```typescript
/// callback_32_65(root)
/// ```
pub fn assert_pinned_template_callback_32_65(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_65")
}

/// ```typescript
/// centralTemplateDraft()
/// ```
pub fn central_template_draft() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "centralTemplateDraft")
}
