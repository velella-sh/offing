//! Scaffold for `src/agent-hooks/pending-patch.ts`.

const SOURCE: &str = "src/agent-hooks/pending-patch.ts";

/// ```typescript
/// pendingPatches(command: string): FilePatch[]
/// ```
pub fn pending_patches(_command_1: &str) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "pendingPatches")
}

/// ```typescript
/// findSequence(lines: readonly string[], expected: readonly string[], start: number): number
/// ```
pub fn find_sequence(
    _lines_1: &[String],
    _expected_2: &[String],
    _start_3: f64,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "findSequence")
}

/// ```typescript
/// callback_31_24(line, offset)
/// ```
pub fn find_sequence_callback_31_24(
    _line_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_24")
}

/// ```typescript
/// readHunks(body: readonly string[]): Hunk[] | undefined
/// ```
pub fn read_hunks(_body_1: &[String]) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "readHunks")
}

/// ```typescript
/// previewPatch(patch: FilePatch, original: string): string | undefined
/// ```
pub fn preview_patch(
    _patch_1: &crate::types::FilePatch,
    _original_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "previewPatch")
}

/// ```typescript
/// callback_64_29(line)
/// ```
pub fn preview_patch_callback_64_29(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_29")
}

/// ```typescript
/// callback_65_24(line)
/// ```
pub fn preview_patch_callback_65_24(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_24")
}
