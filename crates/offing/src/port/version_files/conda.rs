//! Scaffold for `src/version-files/conda.ts`.

const SOURCE: &str = "src/version-files/conda.ts";

/// ```typescript
/// parseCondaEnvironment(contents: string): { python: CondaPython[]; pip: CondaEntry[] }
/// ```
pub fn parse_conda_environment(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCondaEnvironment")
}

/// ```typescript
/// entry(node: unknown): CondaEntry | undefined
/// ```
pub fn parse_conda_environment_entry(
    _node_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "entry")
}
