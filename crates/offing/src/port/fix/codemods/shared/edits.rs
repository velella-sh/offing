//! Scaffold for `src/fix/codemods/shared/edits.ts`.

const SOURCE: &str = "src/fix/codemods/shared/edits.ts";

/// ```typescript
/// applyEdits(source: string, edits: readonly Edit[]): string
/// ```
pub fn apply_edits(_source_1: &str, _edits_2: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "applyEdits")
}

/// ```typescript
/// callback_14_38(left, right)
/// ```
pub fn apply_edits_callback_14_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_38")
}

/// ```typescript
/// diffFor(path: string, before: string, after: string): FilePatch | undefined
/// ```
pub fn diff_for(
    _path_1: &str,
    _before_2: &str,
    _after_3: &str,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "diffFor")
}

/// ```typescript
/// patchFor(path: string, before: string, edits: readonly Edit[], combine = false): FilePatch | undefined
/// ```
pub fn patch_for(
    _path_1: &str,
    _before_2: &str,
    _edits_3: &[serde_json::Value],
    _combine_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "patchFor")
}

/// ```typescript
/// rememberPatchEdits(patch: FilePatch, before: string, edits: readonly Edit[], combine = false): void
/// ```
pub fn remember_patch_edits(
    _patch_1: &crate::types::FilePatch,
    _before_2: &str,
    _edits_3: &[serde_json::Value],
    _combine_4: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "rememberPatchEdits")
}

/// ```typescript
/// labelPatch(patch: FilePatch, fixer: string): FixerPatch
/// ```
pub fn label_patch(
    _patch_1: &crate::types::FilePatch,
    _fixer_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "labelPatch")
}

/// ```typescript
/// composePatches(patches: FixerPatch[]): FixerPatch[]
/// ```
pub fn compose_patches(
    _patches_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "composePatches")
}

/// ```typescript
/// callback_61_30([path, group])
/// ```
pub fn compose_patches_callback_61_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_30")
}

/// ```typescript
/// combineGroup(path: string, group: FixerPatch[]): FixerPatch[]
/// ```
pub fn combine_group(
    _path_1: &str,
    _group_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "combineGroup")
}

/// ```typescript
/// callback_65_32(patch)
/// ```
pub fn combine_group_callback_65_32(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_32")
}

/// ```typescript
/// callback_72_19({ before })
/// ```
pub fn combine_group_callback_72_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_19")
}

/// ```typescript
/// callback_72_76({ combine })
/// ```
pub fn combine_group_callback_72_76(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_76")
}

/// ```typescript
/// callback_74_14({ edits })
/// ```
pub fn combine_group_callback_74_14(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_14")
}

/// ```typescript
/// callback_75_11(left, right)
/// ```
pub fn combine_group_callback_75_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_11")
}

/// ```typescript
/// callback_84_34(item)
/// ```
pub fn combine_group_callback_84_34(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_34")
}
