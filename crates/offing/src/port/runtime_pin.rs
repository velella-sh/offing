//! Scaffold for `src/runtime-pin.ts`.

const SOURCE: &str = "src/runtime-pin.ts";

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}

/// ```typescript
/// readPinnedRuntimes(root: string): Promise<PinnedRuntimes>
/// ```
pub fn read_pinned_runtimes(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readPinnedRuntimes")
}

/// ```typescript
/// toolVersion(name: string): string | undefined
/// ```
pub fn read_pinned_runtimes_tool_version(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "toolVersion")
}

/// ```typescript
/// callback_27_16({ tool, tail })
/// ```
pub fn read_pinned_runtimes_tool_version_callback_27_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_16")
}

/// ```typescript
/// callback_28_50(name)
/// ```
pub fn read_pinned_runtimes_callback_28_50(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_50")
}

/// ```typescript
/// callback_28_105(contents)
/// ```
pub fn read_pinned_runtimes_callback_28_105(
    _contents_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_105")
}

/// ```typescript
/// miseVersion(purl: string): string | undefined
/// ```
pub fn read_pinned_runtimes_mise_version(_purl_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "miseVersion")
}

/// ```typescript
/// callback_32_15(pin)
/// ```
pub fn read_pinned_runtimes_mise_version_callback_32_15(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_15")
}

/// ```typescript
/// isBelowRequirement(pinned: string, minimum: string): boolean
/// ```
pub fn is_below_requirement(_pinned_1: &str, _minimum_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isBelowRequirement")
}

/// ```typescript
/// runtimeConflicts(replacement: string, requires: ReplacementRequirements, pinned: PinnedRuntimes): string[]
/// ```
pub fn runtime_conflicts(
    _replacement_1: &str,
    _requires_2: &crate::types::ReplacementRequirements,
    _pinned_3: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "runtimeConflicts")
}
