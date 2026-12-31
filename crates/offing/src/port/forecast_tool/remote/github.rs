//! Scaffold for `src/forecast-tool/remote/github.ts`.

const SOURCE: &str = "src/forecast-tool/remote/github.ts";

/// ```typescript
/// safePath(path: string): boolean
/// ```
pub fn safe_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "safePath")
}

/// ```typescript
/// callback_36_32(segment)
/// ```
pub fn safe_path_callback_36_32(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_32")
}

/// ```typescript
/// supportedPath(path: string, includePredictionInputs: boolean): boolean
/// ```
pub fn supported_path(
    _path_1: &str,
    _include_prediction_inputs_2: bool,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "supportedPath")
}

/// ```typescript
/// asCandidate(entry: unknown, includePredictionInputs: boolean): TreeFile | ForecastSkippedFile | undefined
/// ```
pub fn as_candidate(
    _entry_1: &serde_json::Value,
    _include_prediction_inputs_2: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asCandidate")
}

/// ```typescript
/// selectFiles(tree: unknown, includePredictionInputs: boolean)
/// ```
pub fn select_files(
    _tree_1: &serde_json::Value,
    _include_prediction_inputs_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectFiles")
}

/// ```typescript
/// skip(path: string, reason: string): void
/// ```
pub fn select_files_skip(_path_1: &str, _reason_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "skip")
}

/// ```typescript
/// callback_84_52(left, right)
/// ```
pub fn select_files_callback_84_52(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_52")
}

/// ```typescript
/// secondaryLimit(response: Response): Promise<boolean>
/// ```
pub fn secondary_limit(_response_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "secondaryLimit")
}

/// ```typescript
/// rateLimitError(response: Response): Promise<Error | undefined>
/// ```
pub fn rate_limit_error(
    _response_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rateLimitError")
}

/// ```typescript
/// responseError(status: number, subject?: string): Error
/// ```
pub fn response_error(
    _status_1: f64,
    _subject_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "responseError")
}

/// ```typescript
/// get(fetchPublic: typeof fetch, url: string, signal?: AbortSignal, subject?: string): Promise<Response>
/// ```
pub fn get(
    _fetch_public_1: &serde_json::Value,
    _url_2: &str,
    _signal_3: Option<&serde_json::Value>,
    _subject_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "get")
}

/// ```typescript
/// callback_144_39()
/// ```
pub fn get_callback_144_39() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_39")
}

/// ```typescript
/// readFile(fetchPublic: typeof fetch, repoAtRef: string, file: TreeFile, signal?: AbortSignal): Promise<ForecastFile | ForecastSkippedFile>
/// ```
pub fn read_file(
    _fetch_public_1: &serde_json::Value,
    _repo_at_ref_2: &str,
    _file_3: &serde_json::Value,
    _signal_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readFile")
}

/// ```typescript
/// parseTree(bytes: Uint8Array): unknown
/// ```
pub fn parse_tree(_bytes_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseTree")
}

/// ```typescript
/// readGitHubForecastFiles(input: { kind: "url"; value: string }, fetchPublic: typeof fetch, signal?: AbortSignal, includePredictionInputs = false)
/// ```
pub fn read_git_hub_forecast_files(
    _input_1: &serde_json::Value,
    _fetch_public_2: &serde_json::Value,
    _signal_3: Option<&serde_json::Value>,
    _include_prediction_inputs_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readGitHubForecastFiles")
}
