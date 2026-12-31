//! Scaffold for `src/ci-templates.ts`.

const SOURCE: &str = "src/ci-templates.ts";

/// ```typescript
/// ciTemplate(platform: CiPlatform, gate: Severity, branch = "main"): string
/// ```
pub fn ci_template(
    _platform_1: &serde_json::Value,
    _gate_2: &crate::types::Severity,
    _branch_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ciTemplate")
}
