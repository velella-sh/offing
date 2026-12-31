//! Scaffold for `src/fix/render-patches.ts`.

const SOURCE: &str = "src/fix/render-patches.ts";

/// ```typescript
/// renderPatches(patches: FilePatch[]): string
/// ```
pub fn render_patches(_patches_1: &[crate::types::FilePatch]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderPatches")
}

/// ```typescript
/// callback_5_22(patch)
/// ```
pub fn render_patches_callback_5_22(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_5_22")
}
