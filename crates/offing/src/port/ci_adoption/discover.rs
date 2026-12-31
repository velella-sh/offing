//! Scaffold for `src/ci-adoption/discover.ts`.

const SOURCE: &str = "src/ci-adoption/discover.ts";

/// ```typescript
/// discoverInstallation(root: string, ignore?: string): Promise<InstallationState>
/// ```
pub fn discover_installation(
    _root_1: &str,
    _ignore_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "discoverInstallation")
}

/// ```typescript
/// callback_20_32({ uses })
/// ```
pub fn discover_installation_callback_20_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_32")
}

/// ```typescript
/// callback_21_37({ uses })
/// ```
pub fn discover_installation_callback_21_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_37")
}
