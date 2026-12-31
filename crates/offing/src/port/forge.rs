//! Scaffold for `src/forge.ts`.

const SOURCE: &str = "src/forge.ts";

/// ```typescript
/// detectForge(env: Env): Forge | undefined
/// ```
pub fn detect_forge(_env_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "detectForge")
}

/// ```typescript
/// origin(url: string | undefined): string | undefined
/// ```
pub fn origin(_url_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "origin")
}

/// ```typescript
/// keepTokenOnForge(env: Env): boolean
/// ```
pub fn keep_token_on_forge(_env_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "keepTokenOnForge")
}

/// ```typescript
/// postCommitStatus(target: Pick<PullRequestCommentTarget, "apiUrl" | "repository" | "token">, sha: string, status: { state: "success" | "failure"; description: string; target_url?: string }): Promise<void>
/// ```
pub fn post_commit_status(
    _target_1: &serde_json::Value,
    _sha_2: &str,
    _status_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "postCommitStatus")
}

/// ```typescript
/// postForgeStatus(env: Env, headSha: string | undefined, findings: number, failed: boolean, fork = false): Promise<void>
/// ```
pub fn post_forge_status(
    _env_1: &serde_json::Value,
    _head_sha_2: Option<&str>,
    _findings_3: f64,
    _failed_4: bool,
    _fork_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "postForgeStatus")
}
