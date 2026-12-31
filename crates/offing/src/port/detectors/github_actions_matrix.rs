//! Scaffold for `src/detectors/github-actions-matrix.ts`.

const SOURCE: &str = "src/detectors/github-actions-matrix.ts";

/// ```typescript
/// runtimeInputText(node: Node): string | undefined
/// ```
pub fn runtime_input_text(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "runtimeInputText")
}

/// ```typescript
/// follow(document: Document, node: unknown): Node | undefined
/// ```
pub fn follow(
    _document_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "follow")
}

/// ```typescript
/// child(document: Document, node: unknown, key: string): Node | undefined
/// ```
pub fn child(
    _document_1: &serde_json::Value,
    _node_2: &serde_json::Value,
    _key_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// contains(value: unknown, rule: unknown): boolean
/// ```
pub fn contains(
    _value_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "contains")
}

/// ```typescript
/// callback_61_37([key, part])
/// ```
pub fn contains_callback_61_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_37")
}

/// ```typescript
/// matches(document: Document, value: Node | undefined, rule: Node): boolean
/// ```
pub fn matches(
    _document_1: &serde_json::Value,
    _value_2: Option<&serde_json::Value>,
    _rule_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// keyText(key: unknown): string
/// ```
pub fn key_text(_key_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "keyText")
}

/// ```typescript
/// vectorsOf(document: Document, matrix: YAMLMap): Array<[string, Node[]]>
/// ```
pub fn vectors_of(
    _document_1: &serde_json::Value,
    _matrix_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "vectorsOf")
}

/// ```typescript
/// callback_73_31(pair): Array<[string, Node[]]>
/// ```
pub fn vectors_of_callback_73_31(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_73_31")
}

/// ```typescript
/// callback_78_55(item)
/// ```
pub fn vectors_of_callback_73_31_callback_78_55(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_55")
}

/// ```typescript
/// entriesOf(document: Document, node: Node | undefined): { entries: Combination[]; dynamic: boolean }
/// ```
pub fn entries_of(
    _document_1: &serde_json::Value,
    _node_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "entriesOf")
}

/// ```typescript
/// callback_87_32(item)
/// ```
pub fn entries_of_callback_87_32(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_32")
}

/// ```typescript
/// callback_88_29(item): item is YAMLMap
/// ```
pub fn entries_of_callback_88_29(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_88_29")
}

/// ```typescript
/// callback_90_5(map)
/// ```
pub fn entries_of_callback_90_5(
    _map_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_5")
}

/// ```typescript
/// callback_92_27(pair): Array<[string, Node]>
/// ```
pub fn entries_of_callback_90_5_callback_92_27(
    _pair_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_92_27")
}

/// ```typescript
/// applyInclude(document: Document, combinations: Combination[], entries: readonly Combination[], vectorKeys: ReadonlySet<string>): void
/// ```
pub fn apply_include(
    _document_1: &serde_json::Value,
    _combinations_2: &[serde_json::Value],
    _entries_3: &[serde_json::Value],
    _vector_keys_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "applyInclude")
}

/// ```typescript
/// callback_110_37(combination)
/// ```
pub fn apply_include_callback_110_37(
    _combination_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_110_37")
}

/// ```typescript
/// callback_111_24([key, node])
/// ```
pub fn apply_include_callback_110_37_callback_111_24(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_24")
}

/// ```typescript
/// jobEntries(root: YAMLMap): readonly { key: unknown; value: unknown }[]
/// ```
pub fn job_entries(_root_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jobEntries")
}

/// ```typescript
/// expandMatrix(document: Document, job: YAMLMap): Matrix | undefined
/// ```
pub fn expand_matrix(
    _document_1: &serde_json::Value,
    _job_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "expandMatrix")
}

/// ```typescript
/// callback_134_31(total, [, values])
/// ```
pub fn expand_matrix_callback_134_31(
    _total_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_31")
}

/// ```typescript
/// callback_138_41(combination)
/// ```
pub fn expand_matrix_callback_138_41(
    _combination_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_41")
}

/// ```typescript
/// callback_138_69(value)
/// ```
pub fn expand_matrix_callback_138_41_callback_138_69(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_69")
}

/// ```typescript
/// callback_142_5(combination)
/// ```
pub fn expand_matrix_callback_142_5(
    _combination_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_142_5")
}

/// ```typescript
/// callback_143_29(rule)
/// ```
pub fn expand_matrix_callback_142_5_callback_143_29(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_29")
}

/// ```typescript
/// callback_143_55([key, node])
/// ```
pub fn expand_matrix_callback_142_5_callback_143_29_callback_143_55(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_55")
}

/// ```typescript
/// callback_146_77([key])
/// ```
pub fn expand_matrix_callback_146_77(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_77")
}

/// ```typescript
/// lookup(scope: InputScope, context: string, path: string[], combination?: Combination): Node | undefined
/// ```
pub fn lookup(
    _scope_1: &serde_json::Value,
    _context_2: &str,
    _path_3: &[String],
    _combination_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lookup")
}

/// ```typescript
/// callback_166_23(env)
/// ```
pub fn lookup_callback_166_23(_env_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_23")
}

/// ```typescript
/// callback_166_71(node)
/// ```
pub fn lookup_callback_166_71(_node_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_71")
}

/// ```typescript
/// callback_167_40(node, key)
/// ```
pub fn lookup_callback_167_40(
    _node_1: &serde_json::Value,
    _key_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_40")
}

/// ```typescript
/// substitute(scope: InputScope, raw: string, combination?: Combination, inEnv = false): Substitution
/// ```
pub fn substitute(
    _scope_1: &serde_json::Value,
    _raw_2: &str,
    _combination_3: Option<&serde_json::Value>,
    _in_env_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "substitute")
}

/// ```typescript
/// callback_173_39(expression: string, context: string, path: string)
/// ```
pub fn substitute_callback_173_39(
    _expression_1: &str,
    _context_2: &str,
    _path_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_39")
}

/// ```typescript
/// usesMatrix(scope: InputScope, raw: string): boolean
/// ```
pub fn uses_matrix(_scope_1: &serde_json::Value, _raw_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "usesMatrix")
}

/// ```typescript
/// callback_197_44([, context, path = ""])
/// ```
pub fn uses_matrix_callback_197_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_197_44")
}

/// ```typescript
/// label(document: Document, combination: Combination): string
/// ```
pub fn label(
    _document_1: &serde_json::Value,
    _combination_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "label")
}

/// ```typescript
/// callback_206_10([key, node])
/// ```
pub fn label_callback_206_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_10")
}

/// ```typescript
/// resolveOne(scope: InputScope, node: Scalar, raw: string, combination: Combination | undefined): ResolvedInput | undefined
/// ```
pub fn resolve_one(
    _scope_1: &serde_json::Value,
    _node_2: &serde_json::Value,
    _raw_3: &str,
    _combination_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resolveOne")
}

/// ```typescript
/// lineOf(target: Node): number
/// ```
pub fn resolve_one_line_of(_target_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// resolveInput(scope: InputScope, node: Scalar): ResolvedInput[]
/// ```
pub fn resolve_input(
    _scope_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "resolveInput")
}

/// ```typescript
/// callback_254_49(entry)
/// ```
pub fn resolve_input_callback_254_49(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_254_49")
}

/// ```typescript
/// matrixNote(combinations: readonly string[] | undefined): string
/// ```
pub fn matrix_note(_combinations_1: Option<&[String]>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "matrixNote")
}
