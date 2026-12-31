//! Scaffold for `src/campaign/forge.ts`.

const SOURCE: &str = "src/campaign/forge.ts";

/// ```typescript
/// record(value: unknown): RecordValue
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// items(value: unknown): RecordValue[]
/// ```
pub fn items(_value_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "items")
}

/// ```typescript
/// id(value: unknown): number
/// ```
pub fn id(_value_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "id")
}

/// ```typescript
/// matchesGitHub(found: RecordValue, expected: RequestIdentity, projectId: number)
/// ```
pub fn matches_git_hub(
    _found_1: &serde_json::Value,
    _expected_2: &serde_json::Value,
    _project_id_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchesGitHub")
}

/// ```typescript
/// matchesGitLab(found: RecordValue, expected: RequestIdentity, projectId: number)
/// ```
pub fn matches_git_lab(
    _found_1: &serde_json::Value,
    _expected_2: &serde_json::Value,
    _project_id_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchesGitLab")
}

/// ```typescript
/// lifecycle(found: RecordValue, gitlab: boolean): Lifecycle
/// ```
pub fn lifecycle(
    _found_1: &serde_json::Value,
    _gitlab_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lifecycle")
}

/// ```typescript
/// matchingBody(body: unknown, { branch, bodySha256 }: RequestIdentity): boolean
/// ```
pub fn matching_body(
    _body_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchingBody")
}

/// ```typescript
/// new(private readonly http: ReturnType<typeof campaignHttp>, private readonly target: HostTarget, private readonly path: string, private readonly projectId: number)
/// ```
pub fn campaign_forge_new(
    _http_1: &serde_json::Value,
    _target_2: &serde_json::Value,
    _path_3: &str,
    _project_id_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// branch(name: string)
/// ```
pub fn campaign_forge_branch(_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "branch")
}

/// ```typescript
/// request(number: number, expected: RequestIdentity)
/// ```
pub fn campaign_forge_request(
    _number_1: f64,
    _expected_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "request")
}

/// ```typescript
/// find(branch: string): Promise<number | undefined>
/// ```
pub fn campaign_forge_find(_branch_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "find")
}

/// ```typescript
/// create(expected: RequestIdentity, title: string, body: string): Promise<number>
/// ```
pub fn campaign_forge_create(
    _expected_1: &serde_json::Value,
    _title_2: &str,
    _body_3: &str,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "create")
}

/// ```typescript
/// close(number: number)
/// ```
pub fn campaign_forge_close(_number_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "close")
}

/// ```typescript
/// signals(number: number, head: string, found: RecordValue)
/// ```
pub fn campaign_forge_signals(
    _number_1: f64,
    _head_2: &str,
    _found_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "signals")
}

/// ```typescript
/// openForge(target: HostTarget, options: HostHttpOptions)
/// ```
pub fn open_forge(
    _target_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "openForge")
}

/// ```typescript
/// gitlabSignals(head: string, found: RecordValue, approved: unknown)
/// ```
pub fn gitlab_signals(
    _head_1: &str,
    _found_2: &serde_json::Value,
    _approved_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlabSignals")
}

/// ```typescript
/// gitlabChecks(state: unknown)
/// ```
pub fn gitlab_checks(_state_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlabChecks")
}

/// ```typescript
/// githubReview(reviews: RecordValue[]): Observation["review"]
/// ```
pub fn github_review(_reviews_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubReview")
}

/// ```typescript
/// githubChecks(checks: RecordValue, statuses: RecordValue, head: string): Observation["checks"]
/// ```
pub fn github_checks(
    _checks_1: &serde_json::Value,
    _statuses_2: &serde_json::Value,
    _head_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "githubChecks")
}

/// ```typescript
/// callback_223_55(run)
/// ```
pub fn github_checks_callback_223_55(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_55")
}

/// ```typescript
/// callback_225_33(run)
/// ```
pub fn github_checks_callback_225_33(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_225_33")
}

/// ```typescript
/// callback_228_20(run)
/// ```
pub fn github_checks_callback_228_20(
    _run_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_20")
}
