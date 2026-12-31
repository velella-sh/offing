//! Scaffold for `src/detectors/kubernetes/parse-helm.ts`.

const SOURCE: &str = "src/detectors/kubernetes/parse-helm.ts";

/// ```typescript
/// scalarField(node: unknown, lines: LineCounter): { value: string; line: number } | undefined
/// ```
pub fn scalar_field(
    _node_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scalarField")
}

/// ```typescript
/// readKubeVersions(chart: YAMLMap, lines: LineCounter): KubeVersionDeclaration[]
/// ```
pub fn read_kube_versions(
    _chart_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readKubeVersions")
}

/// ```typescript
/// templatedField(fields: Array<{ value: string; line: number } | undefined>): { value: string; line: number } | undefined
/// ```
pub fn templated_field(
    _fields_1: &[Option<serde_json::Value>],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "templatedField")
}

/// ```typescript
/// callback_92_22(field)
/// ```
pub fn templated_field_callback_92_22(
    _field_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_22")
}

/// ```typescript
/// readDependency(item: YAMLMap, lines: LineCounter): ChartDependencyDeclaration | ChartUnclassifiedReference | undefined
/// ```
pub fn read_dependency(
    _item_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readDependency")
}

/// ```typescript
/// readDependencies(chart: YAMLMap, lines: LineCounter): { dependencies: ChartDependencyDeclaration[]; unclassified: ChartUnclassifiedReference[] }
/// ```
pub fn read_dependencies(
    _chart_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readDependencies")
}

/// ```typescript
/// parseChart(contents: string): ChartParseResult
/// ```
pub fn parse_chart(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseChart")
}

/// ```typescript
/// actionStart(contents: string, open: number): number
/// ```
pub fn action_start(_contents_1: &str, _open_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "actionStart")
}

/// ```typescript
/// commentActionEnd(contents: string, cursor: number): number | undefined
/// ```
pub fn comment_action_end(_contents_1: &str, _cursor_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "commentActionEnd")
}

/// ```typescript
/// expressionActionEnd(contents: string, cursor: number): number | undefined
/// ```
pub fn expression_action_end(_contents_1: &str, _cursor_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "expressionActionEnd")
}

/// ```typescript
/// actionEnd(contents: string, open: number): number | undefined
/// ```
pub fn action_end(_contents_1: &str, _open_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "actionEnd")
}

/// ```typescript
/// readMaskedAction(contents: string, open: number, taken: number): MaskedAction | undefined
/// ```
pub fn read_masked_action(
    _contents_1: &str,
    _open_2: f64,
    _taken_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readMaskedAction")
}

/// ```typescript
/// maskActions(contents: string, preserve = false): { masked: string; actions: Action[] } | undefined
/// ```
pub fn mask_actions(
    _contents_1: &str,
    _preserve_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "maskActions")
}

/// ```typescript
/// countNewlines(text: string): number
/// ```
pub fn count_newlines(_text_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "countNewlines")
}

/// ```typescript
/// asksCluster(condition: string): boolean
/// ```
pub fn asks_cluster(_condition_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "asksCluster")
}

/// ```typescript
/// guardByLine(actions: Action[], lineCount: number): boolean[] | undefined
/// ```
pub fn guard_by_line(
    _actions_1: &[serde_json::Value],
    _line_count_2: f64,
) -> crate::StubResult<Option<Vec<bool>>> {
    crate::stub(SOURCE, "guardByLine")
}

/// ```typescript
/// callback_276_32(frame)
/// ```
pub fn guard_by_line_callback_276_32(
    _frame_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_276_32")
}

/// ```typescript
/// literalValue(raw: string): string | undefined
/// ```
pub fn literal_value(_raw_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "literalValue")
}

/// ```typescript
/// visibleTemplateLines(contents: string): string[] | undefined
/// ```
pub fn visible_template_lines(_contents_1: &str) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "visibleTemplateLines")
}

/// ```typescript
/// callback_317_20(line, index)
/// ```
pub fn visible_template_lines_callback_317_20(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_317_20")
}

/// ```typescript
/// pairedDeclaration(apiVersions: readonly Candidate[], kinds: readonly Candidate[]): ApiDeclaration | undefined
/// ```
pub fn paired_declaration(
    _api_versions_1: &[serde_json::Value],
    _kinds_2: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "pairedDeclaration")
}

/// ```typescript
/// parseTemplate(contents: string): ApiDeclaration[]
/// ```
pub fn parse_template(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTemplate")
}

/// ```typescript
/// flush(): void
/// ```
pub fn parse_template_flush() -> crate::StubResult<()> {
    crate::stub(SOURCE, "flush")
}
