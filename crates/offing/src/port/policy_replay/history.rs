//! Scaffold for `src/policy-replay/history.ts`.

const SOURCE: &str = "src/policy-replay/history.ts";

/// ```typescript
/// localGit(root: string, args: string[]): string
/// ```
pub fn local_git(_root_1: &str, _args_2: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "localGit")
}

/// ```typescript
/// validateLimit(last: number): void
/// ```
pub fn validate_limit(_last_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateLimit")
}

/// ```typescript
/// parentlessSample(root: string, head: string): ReplaySample
/// ```
pub fn parentless_sample(_root_1: &str, _head_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parentlessSample")
}

/// ```typescript
/// localHistory(root: string, tip: string, last: number): { selection: Extract<ReplaySelection, { kind: "local" }>; samples: ReplaySample[] }
/// ```
pub fn local_history(
    _root_1: &str,
    _tip_2: &str,
    _last_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "localHistory")
}

/// ```typescript
/// callback_42_10(line): ReplaySample
/// ```
pub fn local_history_callback_42_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_10")
}

/// ```typescript
/// remoteHistory(selection: RemoteSelection, acquire: (selection: RemoteSelection) => Promise<readonly RemoteChange[]>): Promise<ReplaySample[]>
/// ```
pub fn remote_history(
    _selection_1: &serde_json::Value,
    _acquire_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "remoteHistory")
}

/// ```typescript
/// callback_73_37(a, b)
/// ```
pub fn remote_history_callback_73_37(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_37")
}

/// ```typescript
/// callback_74_47(change)
/// ```
pub fn remote_history_callback_74_47(
    _change_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_47")
}

/// ```typescript
/// remoteSample(selection: RemoteSelection, change: RemoteChange, received: Set<number>): ReplaySample
/// ```
pub fn remote_sample(
    _selection_1: &serde_json::Value,
    _change_2: &serde_json::Value,
    _received_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "remoteSample")
}
