//! Scaffold for `src/stack-context-local.ts`.

const SOURCE: &str = "src/stack-context-local.ts";

/// ```typescript
/// readCachedFindings(root: string, scannedAt: string, version: string)
/// ```
pub fn read_cached_findings(
    _root_1: &str,
    _scanned_at_2: &str,
    _version_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCachedFindings")
}

/// ```typescript
/// readStackContext(path: string, mode: "cached"): Promise<StackContext | undefined>
/// ```
pub fn read_stack_context(
    _path_1: &str,
    _mode_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readStackContext")
}

/// ```typescript
/// readStackContext(path: string, mode?: "scan", scannedAt?: string): Promise<StackContext>
/// ```
pub fn read_stack_context_2(
    _path_1: &str,
    _mode_2: Option<&str>,
    _scanned_at_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readStackContext")
}

/// ```typescript
/// readStackContext(path: string, mode: "cached" | "scan" = "scan", pinnedScanTime?: string): Promise<StackContext | undefined>
/// ```
pub fn read_stack_context_3(
    _path_1: &str,
    _mode_2: Option<&str>,
    _pinned_scan_time_3: Option<&str>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readStackContext")
}

/// ```typescript
/// callback_45_73({ findings })
/// ```
pub fn read_stack_context_callback_45_73(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_73")
}

/// ```typescript
/// callback_52_42({ usages })
/// ```
pub fn read_stack_context_callback_52_42(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_42")
}

/// ```typescript
/// callback_52_81({ contractId })
/// ```
pub fn read_stack_context_callback_52_81(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_81")
}

/// ```typescript
/// callback_61_42(runtime, version)
/// ```
pub fn read_stack_context_callback_61_42(
    _runtime_1: &serde_json::Value,
    _version_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_42")
}
