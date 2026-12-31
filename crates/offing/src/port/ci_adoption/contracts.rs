//! Scaffold for `src/ci-adoption/contracts.ts`.

const SOURCE: &str = "src/ci-adoption/contracts.ts";

/// ```typescript
/// installationChoice(value: string | undefined): InstallationChoice | undefined
/// ```
pub fn installation_choice(_value_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "installationChoice")
}
