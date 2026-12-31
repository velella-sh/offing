//! Scaffold for `src/kube-release.ts`.

const SOURCE: &str = "src/kube-release.ts";

/// ```typescript
/// parseKubeVersion(value: string): Release | undefined
/// ```
pub fn parse_kube_version(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseKubeVersion")
}
