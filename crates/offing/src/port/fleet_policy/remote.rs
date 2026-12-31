//! Scaffold for `src/fleet-policy/remote.ts`.

const SOURCE: &str = "src/fleet-policy/remote.ts";

/// ```typescript
/// hostToken(provider: PolicyReference["provider"], env: NodeJS.ProcessEnv): string | undefined
/// ```
pub fn host_token(
    _provider_1: &serde_json::Value,
    _env_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "hostToken")
}

/// ```typescript
/// responseText(response: Response): Promise<string>
/// ```
pub fn response_text(_response_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "responseText")
}

/// ```typescript
/// commitFromResponse(text: string, provider: PolicyReference["provider"]): string
/// ```
pub fn commit_from_response(
    _text_1: &str,
    _provider_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "commitFromResponse")
}

/// ```typescript
/// commitEndpoint(reference: PolicyReference): string
/// ```
pub fn commit_endpoint(_reference_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "commitEndpoint")
}

/// ```typescript
/// resolveCommit(reference: PolicyReference, request: typeof fetch | undefined, token?: string): Promise<string>
/// ```
pub fn resolve_commit(
    _reference_1: &serde_json::Value,
    _request_2: Option<&serde_json::Value>,
    _token_3: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "resolveCommit")
}

/// ```typescript
/// policyHost(reference: PolicyReference, token?: string): FleetHost
/// ```
pub fn policy_host(
    _reference_1: &serde_json::Value,
    _token_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "policyHost")
}

/// ```typescript
/// readAtCommit(host: Pick<FleetHost, "fetchFilesAtCommit">, reference: PolicyReference, commit: string)
/// ```
pub fn read_at_commit(
    _host_1: &serde_json::Value,
    _reference_2: &serde_json::Value,
    _commit_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readAtCommit")
}

/// ```typescript
/// includes(path)
/// ```
pub fn read_at_commit_includes(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// fetchRemotePolicy(reference: PolicyReference, request?: typeof fetch, env: NodeJS.ProcessEnv = process.env, host?: Pick<FleetHost, "fetchFilesAtCommit">): Promise<RemotePolicySnapshot>
/// ```
pub fn fetch_remote_policy(
    _reference_1: &serde_json::Value,
    _request_2: Option<&serde_json::Value>,
    _env_3: Option<&serde_json::Value>,
    _host_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fetchRemotePolicy")
}
