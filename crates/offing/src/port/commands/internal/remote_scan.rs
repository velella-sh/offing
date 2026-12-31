//! Scaffold for `src/commands/internal/remote-scan.ts`.

const SOURCE: &str = "src/commands/internal/remote-scan.ts";

/// ```typescript
/// isRemoteRepository(target: string): Promise<boolean>
/// ```
pub fn is_remote_repository(_target_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRemoteRepository")
}

/// ```typescript
/// callback_19_5()
/// ```
pub fn is_remote_repository_callback_19_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_19_5")
}

/// ```typescript
/// callback_20_5(error: NodeJS.ErrnoException)
/// ```
pub fn is_remote_repository_callback_20_5(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_5")
}

/// ```typescript
/// detectorSelection(): Promise<FleetSelection>
/// ```
pub fn detector_selection() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectorSelection")
}

/// ```typescript
/// callback_29_67(file)
/// ```
pub fn detector_selection_callback_29_67(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_67")
}

/// ```typescript
/// includes(file)
/// ```
pub fn detector_selection_includes(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "includes")
}

/// ```typescript
/// withRemoteRepository<T>(name: string, use: (directory: string) => Promise<T>, origin?: string): Promise<T>
/// ```
pub fn with_remote_repository(
    _name_1: &str,
    _ts_use_2: &serde_json::Value,
    _origin_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withRemoteRepository")
}

/// ```typescript
/// interrupted(signal: NodeJS.Signals)
/// ```
pub fn with_remote_repository_interrupted(
    _signal_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "interrupted")
}

/// ```typescript
/// callback_47_85(error: unknown)
/// ```
pub fn with_remote_repository_callback_47_85(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_85")
}
