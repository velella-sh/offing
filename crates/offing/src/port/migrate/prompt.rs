//! Scaffold for `src/migrate/prompt.ts`.

const SOURCE: &str = "src/migrate/prompt.ts";

/// ```typescript
/// buildFindingPacket(scan: ScanResult, findingId: string, worktree: string)
/// ```
pub fn build_finding_packet(
    _scan_1: &crate::types::ScanResult,
    _finding_id_2: &str,
    _worktree_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildFindingPacket")
}

/// ```typescript
/// buildFindingPrompt(scan: ScanResult, findingId: string, worktree: string, redact?: (text: string) => string)
/// ```
pub fn build_finding_prompt(
    _scan_1: &crate::types::ScanResult,
    _finding_id_2: &str,
    _worktree_3: &str,
    _redact_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildFindingPrompt")
}
