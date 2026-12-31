//! Scaffold for `src/fix/action-inputs.ts`.

const SOURCE: &str = "src/fix/action-inputs.ts";

/// ```typescript
/// apiGet(source: ActionSource, path: string): Promise<Record<string, unknown> | undefined>
/// ```
pub fn api_get(
    _source_1: &serde_json::Value,
    _path_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "apiGet")
}

/// ```typescript
/// actionMetadata(source: ActionSource, action: string, ref: string): Promise<ActionMetadata>
/// ```
pub fn action_metadata(
    _source_1: &serde_json::Value,
    _action_2: &str,
    _ts_ref_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionMetadata")
}

/// ```typescript
/// callback_68_7([input, definition])
/// ```
pub fn action_metadata_callback_68_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_7")
}

/// ```typescript
/// callback_70_72(output)
/// ```
pub fn action_metadata_callback_70_72(
    _output_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_72")
}

/// ```typescript
/// usedSteps(contents: string): Map<number, UsedStep>
/// ```
pub fn used_steps(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "usedSteps")
}

/// ```typescript
/// Map(_, node)
/// ```
pub fn used_steps_map(
    _unnamed_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Map")
}

/// ```typescript
/// text(definition: Record<string, unknown>, field: string): string
/// ```
pub fn text(_definition_1: &serde_json::Value, _field_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "text")
}

/// ```typescript
/// compare(used: readonly string[], before: ActionMetadata, after: ActionMetadata)
/// ```
pub fn compare(
    _used_1: &[String],
    _before_2: &serde_json::Value,
    _after_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// callback_118_43(field)
/// ```
pub fn compare_callback_118_43(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_43")
}

/// ```typescript
/// shown(ref: string): string
/// ```
pub fn shown(_ts_ref_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "shown")
}

/// ```typescript
/// plannedBumps(result: ScanResult)
/// ```
pub fn planned_bumps(_result_1: &crate::types::ScanResult) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plannedBumps")
}

/// ```typescript
/// callback_136_81()
/// ```
pub fn planned_bumps_callback_136_81() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_81")
}

/// ```typescript
/// compareBumps(result: ScanResult, source: ActionSource): Promise<Comparison>
/// ```
pub fn compare_bumps(
    _result_1: &crate::types::ScanResult,
    _source_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareBumps")
}

/// ```typescript
/// read(action: string, ref: string)
/// ```
pub fn compare_bumps_read(
    _action_1: &str,
    _ts_ref_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// say(message: string)
/// ```
pub fn compare_bumps_say(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "say")
}

/// ```typescript
/// swapRefusal(step: UsedStep, contents: string, next: ActionMetadata): string | undefined
/// ```
pub fn swap_refusal(
    _step_1: &serde_json::Value,
    _contents_2: &str,
    _next_3: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "swapRefusal")
}

/// ```typescript
/// callback_200_42(name)
/// ```
pub fn swap_refusal_callback_200_42(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_42")
}

/// ```typescript
/// callback_201_38(name)
/// ```
pub fn swap_refusal_callback_201_38(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_38")
}

/// ```typescript
/// callback_202_61(name)
/// ```
pub fn swap_refusal_callback_202_61(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_61")
}

/// ```typescript
/// callback_205_7([name, input])
/// ```
pub fn swap_refusal_callback_205_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_7")
}

/// ```typescript
/// callback_207_10([name])
/// ```
pub fn swap_refusal_callback_207_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_10")
}

/// ```typescript
/// callback_212_28([, name])
/// ```
pub fn swap_refusal_callback_212_28(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_28")
}

/// ```typescript
/// judgeSuccessor({ contents, line, successor }: { contents: string; line: number; successor: string }, shas: ReadonlyMap<string, ReadonlyMap<string, string>>, source: ActionSource): Promise<{ ref: string; note: string } | { stays: string } | undefined>
/// ```
pub fn judge_successor(
    _binding_1: &serde_json::Value,
    _shas_2: &serde_json::Value,
    _source_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "judgeSuccessor")
}

/// ```typescript
/// compareSuccessors(result: ScanResult, source: ActionSource): Promise<Swaps>
/// ```
pub fn compare_successors(
    _result_1: &crate::types::ScanResult,
    _source_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compareSuccessors")
}

/// ```typescript
/// callback_253_5(finding)
/// ```
pub fn compare_successors_callback_253_5(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_5")
}

/// ```typescript
/// callback_260_79()
/// ```
pub fn compare_successors_callback_260_79() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_260_79")
}

/// ```typescript
/// addHeld(plan: FixPlan, held: Comparison["held"]): void
/// ```
pub fn add_held(_plan_1: &serde_json::Value, _held_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addHeld")
}

/// ```typescript
/// callback_284_22(a, b)
/// ```
pub fn add_held_callback_284_22(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_284_22")
}

/// ```typescript
/// addWarnings(plan: FixPlan, warnings: Comparison["warnings"]): void
/// ```
pub fn add_warnings(
    _plan_1: &serde_json::Value,
    _warnings_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addWarnings")
}

/// ```typescript
/// callback_290_35({ path })
/// ```
pub fn add_warnings_callback_290_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_290_35")
}

/// ```typescript
/// callback_290_74(warning)
/// ```
pub fn add_warnings_callback_290_74(
    _warning_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_290_74")
}

/// ```typescript
/// planCheckedFixes(result: ScanResult, source: ActionSource, available: Fixer[] = fixers): Promise<{ plan: FixPlan; plannedFrom: ScanResult; held: string[] }>
/// ```
pub fn plan_checked_fixes(
    _result_1: &crate::types::ScanResult,
    _source_2: &serde_json::Value,
    _available_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planCheckedFixes")
}

/// ```typescript
/// callback_309_13(finding)
/// ```
pub fn plan_checked_fixes_callback_309_13(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_13")
}

/// ```typescript
/// callback_310_10(finding)
/// ```
pub fn plan_checked_fixes_callback_310_10(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_310_10")
}

/// ```typescript
/// callback_320_5([{ location }, reason])
/// ```
pub fn plan_checked_fixes_callback_320_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_320_5")
}
