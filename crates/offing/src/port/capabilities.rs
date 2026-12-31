//! Scaffold for `src/capabilities.ts`.

const SOURCE: &str = "src/capabilities.ts";

/// ```typescript
/// getCapabilityManifest(): CapabilityManifest
/// ```
pub fn get_capability_manifest() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "getCapabilityManifest")
}

/// ```typescript
/// renderCapabilitiesText(value: CapabilityManifest): string
/// ```
pub fn render_capabilities_text(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCapabilitiesText")
}

/// ```typescript
/// callback_31_7(surface)
/// ```
pub fn render_capabilities_text_callback_31_7(
    _surface_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_7")
}

/// ```typescript
/// callback_35_31(capability)
/// ```
pub fn render_capabilities_text_callback_35_31(
    _capability_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_31")
}

#[allow(clippy::module_inception)]
pub mod capabilities;

pub mod constants;

pub mod ecosystems;

pub mod identity;

pub mod manifest;

pub mod schema;

pub mod surfaces;
