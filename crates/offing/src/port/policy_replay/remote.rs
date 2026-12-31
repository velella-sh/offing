//! Scaffold for `src/policy-replay/remote.ts`.

const SOURCE: &str = "src/policy-replay/remote.ts";

/// ```typescript
/// remoteSelection(input: string, last: number): RemoteSelection
/// ```
pub fn remote_selection(_input_1: &str, _last_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remoteSelection")
}

/// ```typescript
/// callback_34_32(part)
/// ```
pub fn remote_selection_callback_34_32(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_32")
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
/// verifiedRef(value: unknown): string | undefined
/// ```
pub fn verified_ref(_value_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "verifiedRef")
}

/// ```typescript
/// providerRow(value: unknown, github: boolean): ProviderSample
/// ```
pub fn provider_row(
    _value_1: &serde_json::Value,
    _github_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "providerRow")
}

/// ```typescript
/// listSamples(root: string, selection: RemoteSelection, signal: AbortSignal): Promise<ProviderSample[]>
/// ```
pub fn list_samples(
    _root_1: &str,
    _selection_2: &serde_json::Value,
    _signal_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "listSamples")
}

/// ```typescript
/// callback_96_27(item: unknown)
/// ```
pub fn list_samples_callback_96_27(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_27")
}

/// ```typescript
/// gitlabRevisions(root: string, repository: string, row: ProviderSample, signal: AbortSignal)
/// ```
pub fn gitlab_revisions(
    _root_1: &str,
    _repository_2: &str,
    _row_3: &serde_json::Value,
    _signal_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gitlabRevisions")
}

/// ```typescript
/// acquireGit(root: string, signal: AbortSignal, args: string[])
/// ```
pub fn acquire_git(
    _root_1: &str,
    _signal_2: &serde_json::Value,
    _args_3: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "acquireGit")
}

/// ```typescript
/// fetchObject(root: string, url: string, sha: string | undefined, signal: AbortSignal)
/// ```
pub fn fetch_object(
    _root_1: &str,
    _url_2: &str,
    _sha_3: Option<&str>,
    _signal_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fetchObject")
}

/// ```typescript
/// acquireRemoteHistory(selection: RemoteSelection): Promise<RemoteCheckout>
/// ```
pub fn acquire_remote_history(
    _selection_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "acquireRemoteHistory")
}

/// ```typescript
/// close()
/// ```
pub fn acquire_remote_history_close() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "close")
}

/// ```typescript
/// callback_157_52()
/// ```
pub fn acquire_remote_history_callback_157_52() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_52")
}

/// ```typescript
/// get(sha: string | undefined)
/// ```
pub fn acquire_remote_history_callback_157_52_get(
    _sha_1: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "get")
}
