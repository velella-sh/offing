//! Scaffold for `src/detectors/kubernetes/helm-charts.ts`.

const SOURCE: &str = "src/detectors/kubernetes/helm-charts.ts";

/// ```typescript
/// repositoryAddress(repository: string): string | undefined
/// ```
pub fn repository_address(_repository_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "repositoryAddress")
}

/// ```typescript
/// chartPublishers(rules: readonly RegistryV2Rule[]): Map<string, string>
/// ```
pub fn chart_publishers(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "chartPublishers")
}

/// ```typescript
/// chartPurl(repository: string, name: string, publishers: ReadonlyMap<string, string>): string | undefined
/// ```
pub fn chart_purl(
    _repository_1: &str,
    _name_2: &str,
    _publishers_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "chartPurl")
}

/// ```typescript
/// chartVersion(version: string | undefined): string | undefined
/// ```
pub fn chart_version(_version_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "chartVersion")
}
