//! Scaffold for `src/mcp/limit.ts`.

const SOURCE: &str = "src/mcp/limit.ts";

/// ```typescript
/// estimateTokens(text: string): number
/// ```
pub fn estimate_tokens(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "estimateTokens")
}

/// ```typescript
/// serialized(value: unknown): string
/// ```
pub fn serialized(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "serialized")
}

/// ```typescript
/// clipText(text: string, limit: number): string
/// ```
pub fn clip_text(_text_1: &str, _limit_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "clipText")
}

/// ```typescript
/// isObject(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObject")
}

/// ```typescript
/// isList(value: unknown): value is unknown[]
/// ```
pub fn is_list(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isList")
}

/// ```typescript
/// clipStrings(node: unknown, limit: number, path: string, clipped: Set<string>): void
/// ```
pub fn clip_strings(
    _node_1: &serde_json::Value,
    _limit_2: f64,
    _path_3: &str,
    _clipped_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "clipStrings")
}

/// ```typescript
/// callback_92_18(element: unknown, index: number)
/// ```
pub fn clip_strings_callback_92_18(
    _element_1: &serde_json::Value,
    _index_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_18")
}

/// ```typescript
/// localSchema(schema: unknown, document: Record<string, unknown>): unknown
/// ```
pub fn local_schema(
    _schema_1: &serde_json::Value,
    _document_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "localSchema")
}

/// ```typescript
/// callback_115_69([key])
/// ```
pub fn local_schema_callback_115_69(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_69")
}

/// ```typescript
/// severityLevels(elementSchema: unknown): unknown[]
/// ```
pub fn severity_levels(
    _element_schema_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "severityLevels")
}

/// ```typescript
/// rankingOf(original: readonly unknown[], elementSchema: unknown): number[]
/// ```
pub fn ranking_of(
    _original_1: &[serde_json::Value],
    _element_schema_2: &serde_json::Value,
) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "rankingOf")
}

/// ```typescript
/// callback_134_41(level, rank)
/// ```
pub fn ranking_of_callback_134_41(
    _level_1: &serde_json::Value,
    _rank_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_41")
}

/// ```typescript
/// rank(element: unknown): number
/// ```
pub fn ranking_of_rank(_element_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "rank")
}

/// ```typescript
/// callback_137_10(_, index)
/// ```
pub fn ranking_of_callback_137_10(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_10")
}

/// ```typescript
/// callback_138_11(left, right)
/// ```
pub fn ranking_of_callback_138_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_11")
}

/// ```typescript
/// listSlots(answer: Record<string, unknown>, schema: Record<string, unknown>): ListSlot[]
/// ```
pub fn list_slots(
    _answer_1: &serde_json::Value,
    _schema_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "listSlots")
}

/// ```typescript
/// visit(node: unknown, at: unknown, path: string, above?: ListSlot, index = 0): void
/// ```
pub fn list_slots_visit(
    _node_1: &serde_json::Value,
    _at_2: &serde_json::Value,
    _path_3: &str,
    _above_4: Option<&serde_json::Value>,
    _index_5: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// callback_163_20(element, position)
/// ```
pub fn list_slots_visit_callback_163_20(
    _element_1: &serde_json::Value,
    _position_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_20")
}

/// ```typescript
/// sync(slot: ListSlot): void
/// ```
pub fn sync(_slot_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "sync")
}

/// ```typescript
/// callback_179_25(element, index)
/// ```
pub fn sync_callback_179_25(
    _element_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_25")
}

/// ```typescript
/// visible(slot: ListSlot): boolean
/// ```
pub fn visible(_slot_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "visible")
}

/// ```typescript
/// insideElement(candidate: ListSlot, list: ListSlot, index: number): boolean
/// ```
pub fn inside_element(
    _candidate_1: &serde_json::Value,
    _list_2: &serde_json::Value,
    _index_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "insideElement")
}

/// ```typescript
/// fewest(slot: ListSlot): Set<number>
/// ```
pub fn fewest(_slot_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fewest")
}

/// ```typescript
/// hasAncestor(slot: ListSlot, ancestor: ListSlot): boolean
/// ```
pub fn has_ancestor(
    _slot_1: &serde_json::Value,
    _ancestor_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasAncestor")
}

/// ```typescript
/// floor(slot: ListSlot, slots: readonly ListSlot[]): void
/// ```
pub fn floor(_slot_1: &serde_json::Value, _slots_2: &[serde_json::Value]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "floor")
}

/// ```typescript
/// nestedKeep(nested: ListSlot, whole: boolean): Set<number>
/// ```
pub fn nested_keep(
    _nested_1: &serde_json::Value,
    _whole_2: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "nestedKeep")
}

/// ```typescript
/// restoreElement(slots: readonly ListSlot[], list: ListSlot, index: number, whole: boolean): void
/// ```
pub fn restore_element(
    _slots_1: &[serde_json::Value],
    _list_2: &serde_json::Value,
    _index_3: f64,
    _whole_4: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "restoreElement")
}

/// ```typescript
/// nextElement(slot: ListSlot): number | undefined
/// ```
pub fn next_element(_slot_1: &serde_json::Value) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "nextElement")
}

/// ```typescript
/// callback_235_28(index)
/// ```
pub fn next_element_callback_235_28(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_235_28")
}

/// ```typescript
/// omissions(slots: readonly ListSlot[]): Omission[]
/// ```
pub fn omissions(_slots_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "omissions")
}

/// ```typescript
/// callback_247_38({ shown, total })
/// ```
pub fn omissions_callback_247_38(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_247_38")
}

/// ```typescript
/// writeMore(state: LimitState, estimatedTokens: number): void
/// ```
pub fn write_more(_state_1: &serde_json::Value, _estimated_tokens_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeMore")
}

/// ```typescript
/// fits(state: LimitState): boolean
/// ```
pub fn fits(_state_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "fits")
}

/// ```typescript
/// measure(state: LimitState): void
/// ```
pub fn measure(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "measure")
}

/// ```typescript
/// keepFirstElements(state: LimitState): void
/// ```
pub fn keep_first_elements(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "keepFirstElements")
}

/// ```typescript
/// priority(slot: ListSlot): number
/// ```
pub fn priority(_slot_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "priority")
}

/// ```typescript
/// restorationOrder(slots: readonly ListSlot[]): ListSlot[]
/// ```
pub fn restoration_order(
    _slots_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "restorationOrder")
}

/// ```typescript
/// callback_312_13(slot)
/// ```
pub fn restoration_order_callback_312_13(
    _slot_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_312_13")
}

/// ```typescript
/// callback_313_11(left, right)
/// ```
pub fn restoration_order_callback_313_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_313_11")
}

/// ```typescript
/// restoreWholeLists(state: LimitState): void
/// ```
pub fn restore_whole_lists(_state_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "restoreWholeLists")
}

/// ```typescript
/// limitToolAnswer(answer: Record<string, unknown>, schema: JsonObject, hint: string): void
/// ```
pub fn limit_tool_answer(
    _answer_1: &serde_json::Value,
    _schema_2: &serde_json::Value,
    _hint_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "limitToolAnswer")
}
