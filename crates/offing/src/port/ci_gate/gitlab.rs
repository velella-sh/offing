//! Scaffold for `src/ci-gate/gitlab.ts`.

const SOURCE: &str = "src/ci-gate/gitlab.ts";

/// ```typescript
/// gitlabRefs(env: NodeJS.ProcessEnv): EventRefs
/// ```
pub fn gitlab_refs(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlabRefs")
}
