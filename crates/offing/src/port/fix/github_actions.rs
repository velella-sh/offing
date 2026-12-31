//! Scaffold for `src/fix/github-actions.ts`.

const SOURCE: &str = "src/fix/github-actions.ts";

/// ```typescript
/// addActionTarget(entry: Targets, finding: Finding, refuse: Refuse | undefined, held: string | undefined): boolean
/// ```
pub fn add_action_target(
    _entry_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _refuse_3: Option<&serde_json::Value>,
    _held_4: Option<&str>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "addActionTarget")
}

/// ```typescript
/// collectTargets(result: ScanResult, refuse: Refuse | undefined, held: string | undefined, runnersHeld: string | undefined): Map<string, Targets>
/// ```
pub fn collect_targets(
    _result_1: &crate::types::ScanResult,
    _refuse_2: Option<&serde_json::Value>,
    _held_3: Option<&str>,
    _runners_held_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectTargets")
}

/// ```typescript
/// unwritable({ ruleId, replacement }: Finding): string
/// ```
pub fn unwritable(_binding_1: &crate::types::Finding) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unwritable")
}

/// ```typescript
/// swapLine(line: string, swap: string): Rewrite | string
/// ```
pub fn swap_line(_line_1: &str, _swap_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "swapLine")
}

/// ```typescript
/// rewriteActions(original: string[], { lines, swaps, findings }: Pick<Targets, "lines" | "swaps" | "findings">, shas: ReadonlyMap<string, Pins>, refuse: Refuse | undefined): { updated: string[]; sources: Set<string> }
/// ```
pub fn rewrite_actions(
    _original_1: &[String],
    _binding_2: &serde_json::Value,
    _shas_3: &serde_json::Value,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteActions")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_175_91([a], [b])
/// ```
pub fn plan_callback_175_91(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_91")
}

/// ```typescript
/// decline(reason: string)
/// ```
pub fn plan_decline(_reason_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_187_61()
/// ```
pub fn plan_callback_187_61() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_187_61")
}

/// ```typescript
/// actionEdits(original: string[], updated: string[]): Edit[]
/// ```
pub fn action_edits(
    _original_1: &[String],
    _updated_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "actionEdits")
}

/// ```typescript
/// callback_209_27(line, index)
/// ```
pub fn action_edits_callback_209_27(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_27")
}

/// ```typescript
/// actionEdit(finding: Finding): ActionEdit | undefined
/// ```
pub fn action_edit(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "actionEdit")
}

/// ```typescript
/// actionBump(finding: Finding, line: string, shas: ReadonlyMap<string, Pins>): { action: string; from: string; to: string } | undefined
/// ```
pub fn action_bump(
    _finding_1: &crate::types::Finding,
    _line_2: &str,
    _shas_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "actionBump")
}

/// ```typescript
/// rewriteLine(line: string | undefined, edit: ActionEdit, pins: Pins): Rewrite | string | undefined
/// ```
pub fn rewrite_line(
    _line_1: Option<&str>,
    _edit_2: &serde_json::Value,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteLine")
}

/// ```typescript
/// rewritePin({ prefix, reference, suffix }: { prefix: string; reference: string; suffix: string }, edit: ActionEdit, pins: Pins): Rewrite | string | undefined
/// ```
pub fn rewrite_pin(
    _binding_1: &serde_json::Value,
    _edit_2: &serde_json::Value,
    _pins_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewritePin")
}

/// ```typescript
/// majorOf(version: string): number
/// ```
pub fn major_of(_version_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "majorOf")
}

/// ```typescript
/// newestPin(pins: Pins, major?: number): [string, string] | undefined
/// ```
pub fn newest_pin(
    _pins_1: &serde_json::Value,
    _major_2: Option<f64>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "newestPin")
}

/// ```typescript
/// callback_299_13([, tag])
/// ```
pub fn newest_pin_callback_299_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_299_13")
}

/// ```typescript
/// callback_300_11([, a], [, b])
/// ```
pub fn newest_pin_callback_300_11(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_300_11")
}

/// ```typescript
/// isActionRule(id: string): boolean
/// ```
pub fn is_action_rule(_id_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isActionRule")
}
