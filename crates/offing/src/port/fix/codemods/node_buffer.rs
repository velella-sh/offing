//! Scaffold for `src/fix/codemods/node-buffer.ts`.

const SOURCE: &str = "src/fix/codemods/node-buffer.ts";

/// ```typescript
/// callback_68_20({ id })
/// ```
pub fn callback_68_20(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_20")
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
/// callback_70_64(path, fileTargets)
/// ```
pub fn plan_callback_70_64(
    _path_1: &serde_json::Value,
    _file_targets_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_64")
}

/// ```typescript
/// planFile(root: string, path: string, fileTargets: readonly Target[], refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _file_targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// decline(reason: string): undefined
/// ```
pub fn plan_file_decline(_reason_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// callback_94_51(candidate)
/// ```
pub fn plan_file_callback_94_51(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_51")
}

/// ```typescript
/// targetsFor(result: ScanResult): Promise<Target[]>
/// ```
pub fn targets_for(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "targetsFor")
}

/// ```typescript
/// matchers(rule)
/// ```
pub fn targets_for_matchers(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matchers")
}

/// ```typescript
/// finding(rule, usage)
/// ```
pub fn targets_for_finding(
    _rule_1: &serde_json::Value,
    _usage_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "finding")
}

/// ```typescript
/// rewriteFor(target: Target, calls: Map<number, Node[]>, source: string): Edit | { reason: string }
/// ```
pub fn rewrite_for(
    _target_1: &serde_json::Value,
    _calls_2: &serde_json::Value,
    _source_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteFor")
}

/// ```typescript
/// callback_135_46(value): value is Node
/// ```
pub fn rewrite_for_callback_135_46(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_135_46")
}

/// ```typescript
/// classify(values: readonly Node[]): Classification
/// ```
pub fn classify(_values_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classify")
}

/// ```typescript
/// classifyNumber(first: Node, values: readonly Node[]): Classification
/// ```
pub fn classify_number(
    _first_1: &serde_json::Value,
    _values_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyNumber")
}

/// ```typescript
/// classifyString(first: Node, values: readonly Node[]): Classification
/// ```
pub fn classify_string(
    _first_1: &serde_json::Value,
    _values_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyString")
}

/// ```typescript
/// hasSubstitution(node: Node): boolean
/// ```
pub fn has_substitution(_node_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasSubstitution")
}

/// ```typescript
/// callback_193_34(child)
/// ```
pub fn has_substitution_callback_193_34(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_34")
}

/// ```typescript
/// encodingProblem(encoding: Node): string | undefined
/// ```
pub fn encoding_problem(_encoding_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "encodingProblem")
}

/// ```typescript
/// classifyArray(_first: Node, values: readonly Node[]): Classification
/// ```
pub fn classify_array(
    _first_1: &serde_json::Value,
    _values_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyArray")
}

/// ```typescript
/// unwrapParentheses(node: Node): Node
/// ```
pub fn unwrap_parentheses(_node_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unwrapParentheses")
}

/// ```typescript
/// callback_213_46(child): child is Node
/// ```
pub fn unwrap_parentheses_callback_213_46(_child_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_213_46")
}

/// ```typescript
/// describe(type: string): string
/// ```
pub fn describe(_ts_type_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describe")
}
