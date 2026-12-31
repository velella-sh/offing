//! Scaffold for `src/fix/helm-chart.ts`.

const SOURCE: &str = "src/fix/helm-chart.ts";

/// ```typescript
/// swapFor(rule: RegistryV2Rule | undefined): Swap | string
/// ```
pub fn swap_for(_rule_1: Option<&serde_json::Value>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "swapFor")
}

/// ```typescript
/// configures(directory: string, key: string): Promise<boolean>
/// ```
pub fn configures(_directory_1: &str, _key_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "configures")
}

/// ```typescript
/// callback_40_74()
/// ```
pub fn configures_callback_40_74() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_74")
}

/// ```typescript
/// rewrite(source: string, node: unknown, value: string): Edit | undefined
/// ```
pub fn rewrite(
    _source_1: &str,
    _node_2: &serde_json::Value,
    _value_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// editsFor(chart: Chart, finding: Finding, swap: Swap): Promise<Edit[] | string>
/// ```
pub fn edits_for(
    _chart_1: &serde_json::Value,
    _finding_2: &crate::types::Finding,
    _swap_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "editsFor")
}

/// ```typescript
/// callback_66_40(entry)
/// ```
pub fn edits_for_callback_66_40(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_40")
}

/// ```typescript
/// readChart(root: string, path: string): Promise<Chart | string>
/// ```
pub fn read_chart(_root_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readChart")
}

/// ```typescript
/// callback_89_5()
/// ```
pub fn read_chart_callback_89_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_5")
}

/// ```typescript
/// callback_90_5()
/// ```
pub fn read_chart_callback_90_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_5")
}

/// ```typescript
/// callback_96_56(item): item is YAMLMap
/// ```
pub fn read_chart_callback_96_56(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_96_56")
}

/// ```typescript
/// callback_97_42(item)
/// ```
pub fn read_chart_callback_97_42(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_42")
}

/// ```typescript
/// planFile(root: string, path: string, targets: readonly { finding: Finding; swap: Swap }[], refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _targets_3: &[serde_json::Value],
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// planHelmChartReplacements(result: ScanResult, refuse: Refuse | undefined, load = async (): Promise<readonly RegistryV2Rule[]> =>
///     validateRegistryV2(await loadDataFile("registry/helm-charts.json")).rules): Promise<FilePatch[]>
/// ```
pub fn plan_helm_chart_replacements(
    _result_1: &crate::types::ScanResult,
    _refuse_2: Option<&serde_json::Value>,
    _load_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planHelmChartReplacements")
}

/// ```typescript
/// callback_131_10(): Promise<readonly RegistryV2Rule[]>
/// ```
pub fn plan_helm_chart_replacements_callback_131_10() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_131_10")
}

/// ```typescript
/// callback_135_44(rule)
/// ```
pub fn plan_helm_chart_replacements_callback_135_44(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_44")
}
