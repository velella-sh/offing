//! Scaffold for `src/fleet/remote.ts`.

const SOURCE: &str = "src/fleet/remote.ts";

/// ```typescript
/// validRepositoryPath(path: string): boolean
/// ```
pub fn valid_repository_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validRepositoryPath")
}

/// ```typescript
/// callback_15_32(segment)
/// ```
pub fn valid_repository_path_callback_15_32(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_15_32")
}

/// ```typescript
/// validCommit(commit: string): boolean
/// ```
pub fn valid_commit(_commit_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validCommit")
}

/// ```typescript
/// githubFleetToken(env: NodeJS.ProcessEnv = process.env): Promise<string | undefined>
/// ```
pub fn github_fleet_token(_env_1: Option<&serde_json::Value>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "githubFleetToken")
}

/// ```typescript
/// callback_29_12()
/// ```
pub fn github_fleet_token_callback_29_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_12")
}

/// ```typescript
/// parseUrl(text: string): URL | null
/// ```
pub fn parse_url(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseUrl")
}

/// ```typescript
/// gitlabBase(value: string): URL
/// ```
pub fn gitlab_base(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlabBase")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// object(value: unknown): Record<string, unknown>
/// ```
pub fn object(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "object")
}

/// ```typescript
/// strings(value: unknown): string[]
/// ```
pub fn strings(_value_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "strings")
}

/// ```typescript
/// callback_65_46(entry): entry is string
/// ```
pub fn strings_callback_65_46(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_65_46")
}

/// ```typescript
/// repository(value: unknown, gitlab: boolean): FleetRepository
/// ```
pub fn repository(
    _value_1: &serde_json::Value,
    _gitlab_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repository")
}

/// ```typescript
/// batchPath(namespace: string, page: number, gitlab: boolean): string
/// ```
pub fn batch_path(_namespace_1: &str, _page_2: f64, _gitlab_3: bool) -> crate::StubResult<String> {
    crate::stub(SOURCE, "batchPath")
}

/// ```typescript
/// hasNext(response: Response, page: number): boolean
/// ```
pub fn has_next(_response_1: &serde_json::Value, _page_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasNext")
}

/// ```typescript
/// branchPath(repo: FleetRepository, gitlab: boolean): string
/// ```
pub fn branch_path(_repo_1: &serde_json::Value, _gitlab_2: bool) -> crate::StubResult<String> {
    crate::stub(SOURCE, "branchPath")
}

/// ```typescript
/// archivePath(repo: FleetRepository, commit: string, gitlab: boolean): string
/// ```
pub fn archive_path(
    _repo_1: &serde_json::Value,
    _commit_2: &str,
    _gitlab_3: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "archivePath")
}

/// ```typescript
/// credentials(token: string | undefined, gitlab: boolean): string | undefined
/// ```
pub fn credentials(_token_1: Option<&str>, _gitlab_2: bool) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "credentials")
}

/// ```typescript
/// listRepositories(transport: FleetTransport, namespace: string): Promise<FleetRepository[]>
/// ```
pub fn list_repositories(
    _transport_1: &serde_json::Value,
    _namespace_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "listRepositories")
}

/// ```typescript
/// branchHead(transport: FleetTransport, repo: FleetRepository): Promise<string>
/// ```
pub fn branch_head(
    _transport_1: &serde_json::Value,
    _repo_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "branchHead")
}

/// ```typescript
/// workflowCommit(transport: FleetTransport, repository: string, ref: string): Promise<string>
/// ```
pub fn workflow_commit(
    _transport_1: &serde_json::Value,
    _repository_2: &str,
    _ts_ref_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "workflowCommit")
}

/// ```typescript
/// fetchPinned(transport: FleetTransport, repo: FleetRepository, commit: string, directory: string, selection: FleetSelection): Promise<number>
/// ```
pub fn fetch_pinned(
    _transport_1: &serde_json::Value,
    _repo_2: &serde_json::Value,
    _commit_3: &str,
    _directory_4: &str,
    _selection_5: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fetchPinned")
}

/// ```typescript
/// fetchPublicTree(name: string, directory: string, selection: FleetSelection, origin = GITHUB_ORIGIN): Promise<number>
/// ```
pub fn fetch_public_tree(
    _name_1: &str,
    _directory_2: &str,
    _selection_3: &serde_json::Value,
    _origin_4: Option<&serde_json::Value>,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "fetchPublicTree")
}

/// ```typescript
/// remoteFleetHost(api: URL, base: URL, gitlab: boolean, token: string | undefined, options: RemoteOptions): FleetHost
/// ```
pub fn remote_fleet_host(
    _api_1: &serde_json::Value,
    _base_2: &serde_json::Value,
    _gitlab_3: bool,
    _token_4: Option<&str>,
    _options_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remoteFleetHost")
}

/// ```typescript
/// listRepositories(namespace)
/// ```
pub fn remote_fleet_host_list_repositories(
    _namespace_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "listRepositories")
}

/// ```typescript
/// readDefaultBranchHead(repo)
/// ```
pub fn remote_fleet_host_read_default_branch_head(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readDefaultBranchHead")
}

/// ```typescript
/// readRepository(name: string)
/// ```
pub fn remote_fleet_host_read_repository(_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRepository")
}

/// ```typescript
/// resolveWorkflowRef(name: string, ref: string)
/// ```
pub fn remote_fleet_host_resolve_workflow_ref(
    _name_1: &str,
    _ts_ref_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveWorkflowRef")
}

/// ```typescript
/// fetchFilesAtCommit(repo, commit, directory, selection)
/// ```
pub fn remote_fleet_host_fetch_files_at_commit(
    _repo_1: &serde_json::Value,
    _commit_2: &serde_json::Value,
    _directory_3: &serde_json::Value,
    _selection_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fetchFilesAtCommit")
}

/// ```typescript
/// forgeApi(gitlab: boolean, base: URL): URL
/// ```
pub fn forge_api(
    _gitlab_1: bool,
    _base_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "forgeApi")
}

/// ```typescript
/// githubFleetHost(token?: string, options: RemoteOptions = {}): FleetHost
/// ```
pub fn github_fleet_host(
    _token_1: Option<&str>,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubFleetHost")
}

/// ```typescript
/// gitlabFleetHost(url: string, token?: string, options: RemoteOptions = {}): FleetHost
/// ```
pub fn gitlab_fleet_host(
    _url_1: &str,
    _token_2: Option<&str>,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlabFleetHost")
}

/// ```typescript
/// fleetHostFor(gitlab?: boolean, gitlabUrl?: string): Promise<FleetHost>
/// ```
pub fn fleet_host_for(
    _gitlab_1: Option<bool>,
    _gitlab_url_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fleetHostFor")
}
