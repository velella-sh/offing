//! Scaffold for `src/fix/codemods/k8s-ingress-v1.ts`.

const SOURCE: &str = "src/fix/codemods/k8s-ingress-v1.ts";

/// ```typescript
/// position(source: Source, node: unknown): { line: number; column: number } | undefined
/// ```
pub fn position(
    _source_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "position")
}

/// ```typescript
/// pairOf(map: YAMLMap, key: string): Pair | undefined
/// ```
pub fn pair_of(
    _map_1: &serde_json::Value,
    _key_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "pairOf")
}

/// ```typescript
/// callback_85_25(item)
/// ```
pub fn pair_of_callback_85_25(_item_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_25")
}

/// ```typescript
/// keyName(pair: Pair): string
/// ```
pub fn key_name(_pair_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "keyName")
}

/// ```typescript
/// inlineValue(source: Source, node: unknown, what: string): InlineValue | Refusal
/// ```
pub fn inline_value(
    _source_1: &serde_json::Value,
    _node_2: &serde_json::Value,
    _what_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inlineValue")
}

/// ```typescript
/// blockMapping(source: Source, node: unknown, what: string): YAMLMap | Refusal
/// ```
pub fn block_mapping(
    _source_1: &serde_json::Value,
    _node_2: &serde_json::Value,
    _what_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blockMapping")
}

/// ```typescript
/// blockSequence(source: Source, node: unknown, what: string): YAMLSeq | Refusal
/// ```
pub fn block_sequence(
    _source_1: &serde_json::Value,
    _node_2: &serde_json::Value,
    _what_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blockSequence")
}

/// ```typescript
/// usesAnchor(document: Document.Parsed): boolean
/// ```
pub fn uses_anchor(_document_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "usesAnchor")
}

/// ```typescript
/// Alias()
/// ```
pub fn uses_anchor_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// Node(_key, node)
/// ```
pub fn uses_anchor_node(
    _key_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Node")
}

/// ```typescript
/// leadingWhitespace(line: string): string
/// ```
pub fn leading_whitespace(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "leadingWhitespace")
}

/// ```typescript
/// documentRefusal(source: Source, document: Document.Parsed): string | undefined
/// ```
pub fn document_refusal(
    _source_1: &serde_json::Value,
    _document_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "documentRefusal")
}

/// ```typescript
/// callback_162_18(line)
/// ```
pub fn document_refusal_callback_162_18(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_18")
}

/// ```typescript
/// callback_164_18(line)
/// ```
pub fn document_refusal_callback_164_18(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_18")
}

/// ```typescript
/// ingressAt(source: Source, line: number): Ingress | Refusal
/// ```
pub fn ingress_at(
    _source_1: &serde_json::Value,
    _line_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ingressAt")
}

/// ```typescript
/// renameKey(source: Source, pair: Pair, from: string, to: string): { text: string } | Refusal
/// ```
pub fn rename_key(
    _source_1: &serde_json::Value,
    _pair_2: &serde_json::Value,
    _from_3: &str,
    _to_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "renameKey")
}

/// ```typescript
/// portBlock(port: InlineValue, pad: string, inner: string): string[] | Refusal
/// ```
pub fn port_block(
    _port_1: &serde_json::Value,
    _pad_2: &str,
    _inner_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "portBlock")
}

/// ```typescript
/// backendValues(source: Source, mapping: YAMLMap): { name: InlineValue; port: InlineValue } | Refusal
/// ```
pub fn backend_values(
    _source_1: &serde_json::Value,
    _mapping_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "backendValues")
}

/// ```typescript
/// serviceBlock(name: InlineValue, port: InlineValue, column: number, step: number): string[] | Refusal
/// ```
pub fn service_block(
    _name_1: &serde_json::Value,
    _port_2: &serde_json::Value,
    _column_3: f64,
    _step_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "serviceBlock")
}

/// ```typescript
/// backendRewrite(source: Source, pair: Pair, mapping: YAMLMap, rename: string | undefined): Rewrite | Refusal
/// ```
pub fn backend_rewrite(
    _source_1: &serde_json::Value,
    _pair_2: &serde_json::Value,
    _mapping_3: &serde_json::Value,
    _rename_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "backendRewrite")
}

/// ```typescript
/// pathTypeRewrite(source: Source, item: YAMLMap): Rewrite | Refusal
/// ```
pub fn path_type_rewrite(
    _source_1: &serde_json::Value,
    _item_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pathTypeRewrite")
}

/// ```typescript
/// pathRewrites(source: Source, item: YAMLMap): Rewrite[] | Refusal
/// ```
pub fn path_rewrites(
    _source_1: &serde_json::Value,
    _item_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pathRewrites")
}

/// ```typescript
/// callback_270_35(entry)
/// ```
pub fn path_rewrites_callback_270_35(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_270_35")
}

/// ```typescript
/// httpRewrites(source: Source, rule: YAMLMap): Rewrite[] | Refusal
/// ```
pub fn http_rewrites(
    _source_1: &serde_json::Value,
    _rule_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "httpRewrites")
}

/// ```typescript
/// rulesRewrites(source: Source, rules: YAMLSeq): Rewrite[] | Refusal
/// ```
pub fn rules_rewrites(
    _source_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesRewrites")
}

/// ```typescript
/// specRewrites(source: Source, spec: YAMLMap): Rewrite[] | Refusal
/// ```
pub fn spec_rewrites(
    _source_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "specRewrites")
}

/// ```typescript
/// ingressRewrites(source: Source, ingress: Ingress): Rewrite[] | Refusal
/// ```
pub fn ingress_rewrites(
    _source_1: &serde_json::Value,
    _ingress_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "ingressRewrites")
}

/// ```typescript
/// applyRewrites(lines: string[], rewrites: Rewrite[]): string[]
/// ```
pub fn apply_rewrites(
    _lines_1: &[String],
    _rewrites_2: &[serde_json::Value],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "applyRewrites")
}

/// ```typescript
/// callback_363_44(left, right)
/// ```
pub fn apply_rewrites_callback_363_44(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_363_44")
}

/// ```typescript
/// lineEdits(file: FileRewrites)
/// ```
pub fn line_edits(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineEdits")
}

/// ```typescript
/// callback_373_36(line)
/// ```
pub fn line_edits_callback_373_36(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_373_36")
}

/// ```typescript
/// callback_378_28(edit)
/// ```
pub fn line_edits_callback_378_28(
    _edit_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_378_28")
}

/// ```typescript
/// parseSource(contents: string): Source | Refusal
/// ```
pub fn parse_source(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseSource")
}

/// ```typescript
/// callback_390_24(document)
/// ```
pub fn parse_source_callback_390_24(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_390_24")
}

/// ```typescript
/// at(offset)
/// ```
pub fn parse_source_at(_offset_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "at")
}

/// ```typescript
/// targetsByPath(findings: Finding[], refuse: Refuse | undefined): Map<string, Target[]>
/// ```
pub fn targets_by_path(
    _findings_1: &[crate::types::Finding],
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetsByPath")
}

/// ```typescript
/// rewritesForFile(root: string, path: string, targets: Target[], refuse: Refuse | undefined): Promise<FileRewrites | undefined>
/// ```
pub fn rewrites_for_file(
    _root_1: &str,
    _path_2: &str,
    _targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rewritesForFile")
}

/// ```typescript
/// decline(reason: string)
/// ```
pub fn rewrites_for_file_decline(_reason_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "decline")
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
/// callback_479_70([left], [right])
/// ```
pub fn plan_callback_479_70(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_479_70")
}
