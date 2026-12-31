//! Scaffold for `src/dependency-bot-companion/patch.ts`.

const SOURCE: &str = "src/dependency-bot-companion/patch.ts";

/// ```typescript
/// remainingActionRefs(groups: readonly ReviewedUpgrade[]): Remaining[]
/// ```
pub fn remaining_action_refs(
    _groups_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "remainingActionRefs")
}

/// ```typescript
/// callback_20_25({ ecosystem, basis, identity, from, to, evidence })
/// ```
pub fn remaining_action_refs_callback_20_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_25")
}

/// ```typescript
/// callback_22_26({ head, decision })
/// ```
pub fn remaining_action_refs_callback_20_25_callback_22_26(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_26")
}

/// ```typescript
/// lineKey(path: string, line: number): string
/// ```
pub fn line_key(_path_1: &str, _line_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "lineKey")
}

/// ```typescript
/// provenLines(remaining: readonly Remaining[]): Map<string, Remaining>
/// ```
pub fn proven_lines(_remaining_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "provenLines")
}

/// ```typescript
/// callback_43_24([key, candidates])
/// ```
pub fn proven_lines_callback_43_24(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_24")
}

/// ```typescript
/// matchesTransition(target: Remaining | undefined, finding: Finding | undefined, anchor: string | undefined, pins: Awaited<ReturnType<typeof loadShaRegistry>>): boolean
/// ```
pub fn matches_transition(
    _target_1: Option<&serde_json::Value>,
    _finding_2: Option<&crate::types::Finding>,
    _anchor_3: Option<&str>,
    _pins_4: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesTransition")
}

/// ```typescript
/// verifiedPatch(root: string, remaining: readonly Remaining[]): Promise<string | undefined>
/// ```
pub fn verified_patch(
    _root_1: &str,
    _remaining_2: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "verifiedPatch")
}

/// ```typescript
/// scan(directory: string, scannedAt?: string)
/// ```
pub fn verified_patch_scan(
    _directory_1: &str,
    _scanned_at_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// callback_64_5({ location })
/// ```
pub fn verified_patch_callback_64_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_5")
}

/// ```typescript
/// callback_75_68(directory)
/// ```
pub fn verified_patch_callback_75_68(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_68")
}

/// ```typescript
/// exactTransitions(patches: FixPlan["patches"], targets: readonly FixTarget[], findings: readonly Finding[], lines: ReadonlyMap<string, Remaining>): Promise<boolean>
/// ```
pub fn exact_transitions(
    _patches_1: &serde_json::Value,
    _targets_2: &[serde_json::Value],
    _findings_3: &[crate::types::Finding],
    _lines_4: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "exactTransitions")
}

/// ```typescript
/// callback_92_37(item)
/// ```
pub fn exact_transitions_callback_92_37(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_37")
}

/// ```typescript
/// callback_94_9(item)
/// ```
pub fn exact_transitions_callback_94_9(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_9")
}

/// ```typescript
/// companionPatch(root: string, head: string, groups: readonly ReviewedUpgrade[])
/// ```
pub fn companion_patch(
    _root_1: &str,
    _head_2: &str,
    _groups_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "companionPatch")
}
