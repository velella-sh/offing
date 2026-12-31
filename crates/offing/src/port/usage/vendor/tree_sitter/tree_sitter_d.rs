//! Scaffold for `src/usage/vendor/tree-sitter/tree-sitter.d.ts`.

const SOURCE: &str = "src/usage/vendor/tree-sitter/tree-sitter.d.ts";

/// ```typescript
/// init(moduleOptions?: { locateFile: (_file: string, _folder: string) => string; }): Promise<void>
/// ```
pub fn parser_init(_module_options_1: Option<&serde_json::Value>) -> crate::StubResult<()> {
    crate::stub(SOURCE, "init")
}

/// ```typescript
/// new()
/// ```
pub fn parser_new() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// delete(): void
/// ```
pub fn parser_delete() -> crate::StubResult<()> {
    crate::stub(SOURCE, "delete")
}

/// ```typescript
/// setLanguage(language: Language | null): this
/// ```
pub fn parser_set_language(
    _language_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setLanguage")
}

/// ```typescript
/// parse(callback: string | ParseCallback, oldTree?: Tree | null, options?: ParseOptions): Tree | null
/// ```
pub fn parser_parse(
    _callback_1: &serde_json::Value,
    _old_tree_2: Option<&serde_json::Value>,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// reset(): void
/// ```
pub fn parser_reset() -> crate::StubResult<()> {
    crate::stub(SOURCE, "reset")
}

/// ```typescript
/// getIncludedRanges(): Range[]
/// ```
pub fn parser_get_included_ranges() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "getIncludedRanges")
}

/// ```typescript
/// getTimeoutMicros(): number
/// ```
pub fn parser_get_timeout_micros() -> crate::StubResult<f64> {
    crate::stub(SOURCE, "getTimeoutMicros")
}

/// ```typescript
/// setTimeoutMicros(timeout: number): void
/// ```
pub fn parser_set_timeout_micros(_timeout_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setTimeoutMicros")
}

/// ```typescript
/// setLogger(callback: LogCallback | boolean | null): this
/// ```
pub fn parser_set_logger(_callback_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "setLogger")
}

/// ```typescript
/// getLogger(): LogCallback | null
/// ```
pub fn parser_get_logger() -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "getLogger")
}

/// ```typescript
/// fieldIdForName(fieldName: string): number | null
/// ```
pub fn language_field_id_for_name(_field_name_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "fieldIdForName")
}

/// ```typescript
/// fieldNameForId(fieldId: number): string | null
/// ```
pub fn language_field_name_for_id(_field_id_1: f64) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fieldNameForId")
}

/// ```typescript
/// idForNodeType(type: string, named: boolean): number | null
/// ```
pub fn language_id_for_node_type(
    _ts_type_1: &str,
    _named_2: bool,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "idForNodeType")
}

/// ```typescript
/// nodeTypeForId(typeId: number): string | null
/// ```
pub fn language_node_type_for_id(_type_id_1: f64) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "nodeTypeForId")
}

/// ```typescript
/// nodeTypeIsNamed(typeId: number): boolean
/// ```
pub fn language_node_type_is_named(_type_id_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nodeTypeIsNamed")
}

/// ```typescript
/// nodeTypeIsVisible(typeId: number): boolean
/// ```
pub fn language_node_type_is_visible(_type_id_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nodeTypeIsVisible")
}

/// ```typescript
/// subtypes(supertype: number): number[]
/// ```
pub fn language_subtypes(_supertype_1: f64) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "subtypes")
}

/// ```typescript
/// nextState(stateId: number, typeId: number): number
/// ```
pub fn language_next_state(_state_id_1: f64, _type_id_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "nextState")
}

/// ```typescript
/// lookaheadIterator(stateId: number): LookaheadIterator | null
/// ```
pub fn language_lookahead_iterator(
    _state_id_1: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lookaheadIterator")
}

/// ```typescript
/// query(source: string): Query
/// ```
pub fn language_query(_source_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "query")
}

/// ```typescript
/// load(input: string | Uint8Array): Promise<Language>
/// ```
pub fn language_load(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "load")
}

/// ```typescript
/// copy(): Tree
/// ```
pub fn tree_copy() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "copy")
}

/// ```typescript
/// delete(): void
/// ```
pub fn tree_delete() -> crate::StubResult<()> {
    crate::stub(SOURCE, "delete")
}

/// ```typescript
/// rootNodeWithOffset(offsetBytes: number, offsetExtent: Point): Node
/// ```
pub fn tree_root_node_with_offset(
    _offset_bytes_1: f64,
    _offset_extent_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rootNodeWithOffset")
}

/// ```typescript
/// edit(edit: Edit): void
/// ```
pub fn tree_edit(_edit_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "edit")
}

/// ```typescript
/// walk(): TreeCursor
/// ```
pub fn tree_walk() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// getChangedRanges(other: Tree): Range[]
/// ```
pub fn tree_get_changed_ranges(
    _other_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "getChangedRanges")
}

/// ```typescript
/// getIncludedRanges(): Range[]
/// ```
pub fn tree_get_included_ranges() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "getIncludedRanges")
}

/// ```typescript
/// equals(other: Node): boolean
/// ```
pub fn node_equals(_other_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "equals")
}

/// ```typescript
/// child(index: number): Node | null
/// ```
pub fn node_child(_index_1: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// namedChild(index: number): Node | null
/// ```
pub fn node_named_child(_index_1: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "namedChild")
}

/// ```typescript
/// childForFieldId(fieldId: number): Node | null
/// ```
pub fn node_child_for_field_id(_field_id_1: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "childForFieldId")
}

/// ```typescript
/// childForFieldName(fieldName: string): Node | null
/// ```
pub fn node_child_for_field_name(
    _field_name_1: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "childForFieldName")
}

/// ```typescript
/// fieldNameForChild(index: number): string | null
/// ```
pub fn node_field_name_for_child(_index_1: f64) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fieldNameForChild")
}

/// ```typescript
/// fieldNameForNamedChild(index: number): string | null
/// ```
pub fn node_field_name_for_named_child(_index_1: f64) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fieldNameForNamedChild")
}

/// ```typescript
/// childrenForFieldName(fieldName: string): (Node | null)[]
/// ```
pub fn node_children_for_field_name(
    _field_name_1: &str,
) -> crate::StubResult<Vec<Option<serde_json::Value>>> {
    crate::stub(SOURCE, "childrenForFieldName")
}

/// ```typescript
/// childrenForFieldId(fieldId: number): (Node | null)[]
/// ```
pub fn node_children_for_field_id(
    _field_id_1: f64,
) -> crate::StubResult<Vec<Option<serde_json::Value>>> {
    crate::stub(SOURCE, "childrenForFieldId")
}

/// ```typescript
/// firstChildForIndex(index: number): Node | null
/// ```
pub fn node_first_child_for_index(_index_1: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstChildForIndex")
}

/// ```typescript
/// firstNamedChildForIndex(index: number): Node | null
/// ```
pub fn node_first_named_child_for_index(
    _index_1: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstNamedChildForIndex")
}

/// ```typescript
/// descendantsOfType(types: string | string[], startPosition?: Point, endPosition?: Point): (Node | null)[]
/// ```
pub fn node_descendants_of_type(
    _types_1: &serde_json::Value,
    _start_position_2: Option<&serde_json::Value>,
    _end_position_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<Option<serde_json::Value>>> {
    crate::stub(SOURCE, "descendantsOfType")
}

/// ```typescript
/// childWithDescendant(descendant: Node): Node | null
/// ```
pub fn node_child_with_descendant(
    _descendant_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "childWithDescendant")
}

/// ```typescript
/// descendantForIndex(start: number, end?: number): Node | null
/// ```
pub fn node_descendant_for_index(
    _start_1: f64,
    _end_2: Option<f64>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "descendantForIndex")
}

/// ```typescript
/// namedDescendantForIndex(start: number, end?: number): Node | null
/// ```
pub fn node_named_descendant_for_index(
    _start_1: f64,
    _end_2: Option<f64>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "namedDescendantForIndex")
}

/// ```typescript
/// descendantForPosition(start: Point, end?: Point): Node | null
/// ```
pub fn node_descendant_for_position(
    _start_1: &serde_json::Value,
    _end_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "descendantForPosition")
}

/// ```typescript
/// namedDescendantForPosition(start: Point, end?: Point): Node | null
/// ```
pub fn node_named_descendant_for_position(
    _start_1: &serde_json::Value,
    _end_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "namedDescendantForPosition")
}

/// ```typescript
/// walk(): TreeCursor
/// ```
pub fn node_walk() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// edit(edit: Edit): void
/// ```
pub fn node_edit(_edit_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "edit")
}

/// ```typescript
/// toString(): string
/// ```
pub fn node_to_string() -> crate::StubResult<String> {
    crate::stub(SOURCE, "toString")
}

/// ```typescript
/// copy(): TreeCursor
/// ```
pub fn tree_cursor_copy() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "copy")
}

/// ```typescript
/// delete(): void
/// ```
pub fn tree_cursor_delete() -> crate::StubResult<()> {
    crate::stub(SOURCE, "delete")
}

/// ```typescript
/// gotoFirstChild(): boolean
/// ```
pub fn tree_cursor_goto_first_child() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoFirstChild")
}

/// ```typescript
/// gotoLastChild(): boolean
/// ```
pub fn tree_cursor_goto_last_child() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoLastChild")
}

/// ```typescript
/// gotoParent(): boolean
/// ```
pub fn tree_cursor_goto_parent() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoParent")
}

/// ```typescript
/// gotoNextSibling(): boolean
/// ```
pub fn tree_cursor_goto_next_sibling() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoNextSibling")
}

/// ```typescript
/// gotoPreviousSibling(): boolean
/// ```
pub fn tree_cursor_goto_previous_sibling() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoPreviousSibling")
}

/// ```typescript
/// gotoDescendant(goalDescendantIndex: number): void
/// ```
pub fn tree_cursor_goto_descendant(_goal_descendant_index_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "gotoDescendant")
}

/// ```typescript
/// gotoFirstChildForIndex(goalIndex: number): boolean
/// ```
pub fn tree_cursor_goto_first_child_for_index(_goal_index_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoFirstChildForIndex")
}

/// ```typescript
/// gotoFirstChildForPosition(goalPosition: Point): boolean
/// ```
pub fn tree_cursor_goto_first_child_for_position(
    _goal_position_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "gotoFirstChildForPosition")
}

/// ```typescript
/// reset(node: Node): void
/// ```
pub fn tree_cursor_reset(_node_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reset")
}

/// ```typescript
/// resetTo(cursor: TreeCursor): void
/// ```
pub fn tree_cursor_reset_to(_cursor_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "resetTo")
}

/// ```typescript
/// new(language: Language, source: string)
/// ```
pub fn query_new(
    _language_1: &serde_json::Value,
    _source_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// delete(): void
/// ```
pub fn query_delete() -> crate::StubResult<()> {
    crate::stub(SOURCE, "delete")
}

/// ```typescript
/// matches(node: Node, options?: QueryOptions): QueryMatch[]
/// ```
pub fn query_matches(
    _node_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// captures(node: Node, options?: QueryOptions): QueryCapture[]
/// ```
pub fn query_captures(
    _node_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "captures")
}

/// ```typescript
/// predicatesForPattern(patternIndex: number): QueryPredicate[]
/// ```
pub fn query_predicates_for_pattern(
    _pattern_index_1: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "predicatesForPattern")
}

/// ```typescript
/// disableCapture(captureName: string): void
/// ```
pub fn query_disable_capture(_capture_name_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "disableCapture")
}

/// ```typescript
/// disablePattern(patternIndex: number): void
/// ```
pub fn query_disable_pattern(_pattern_index_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "disablePattern")
}

/// ```typescript
/// didExceedMatchLimit(): boolean
/// ```
pub fn query_did_exceed_match_limit() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "didExceedMatchLimit")
}

/// ```typescript
/// startIndexForPattern(patternIndex: number): number
/// ```
pub fn query_start_index_for_pattern(_pattern_index_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "startIndexForPattern")
}

/// ```typescript
/// endIndexForPattern(patternIndex: number): number
/// ```
pub fn query_end_index_for_pattern(_pattern_index_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "endIndexForPattern")
}

/// ```typescript
/// patternCount(): number
/// ```
pub fn query_pattern_count() -> crate::StubResult<f64> {
    crate::stub(SOURCE, "patternCount")
}

/// ```typescript
/// captureIndexForName(captureName: string): number
/// ```
pub fn query_capture_index_for_name(_capture_name_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "captureIndexForName")
}

/// ```typescript
/// isPatternRooted(patternIndex: number): boolean
/// ```
pub fn query_is_pattern_rooted(_pattern_index_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPatternRooted")
}

/// ```typescript
/// isPatternNonLocal(patternIndex: number): boolean
/// ```
pub fn query_is_pattern_non_local(_pattern_index_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPatternNonLocal")
}

/// ```typescript
/// isPatternGuaranteedAtStep(byteIndex: number): boolean
/// ```
pub fn query_is_pattern_guaranteed_at_step(_byte_index_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPatternGuaranteedAtStep")
}

/// ```typescript
/// delete(): void
/// ```
pub fn lookahead_iterator_delete() -> crate::StubResult<()> {
    crate::stub(SOURCE, "delete")
}

/// ```typescript
/// reset(language: Language, stateId: number): boolean
/// ```
pub fn lookahead_iterator_reset(
    _language_1: &serde_json::Value,
    _state_id_2: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "reset")
}

/// ```typescript
/// resetState(stateId: number): boolean
/// ```
pub fn lookahead_iterator_reset_state(_state_id_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "resetState")
}

/// ```typescript
/// [Symbol.iterator](): Iterator<string>
/// ```
pub fn lookahead_iterator_symbol_iterator() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "[Symbol.iterator]")
}
