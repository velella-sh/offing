//! Scaffold for `src/fix/codemods/shared/kubernetes-schema.ts`.

const SOURCE: &str = "src/fix/codemods/shared/kubernetes-schema.ts";

/// ```typescript
/// structuralApi(from: string, kind: string): StructuralApi | undefined
/// ```
pub fn structural_api(
    _from_1: &str,
    _kind_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "structuralApi")
}

/// ```typescript
/// collect(resources: Map<number, Resource>, lines: LineCounter, map: YAMLMap, anchored: boolean, depth = 0)
/// ```
pub fn collect(
    _resources_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
    _map_3: &serde_json::Value,
    _anchored_4: bool,
    _depth_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collect")
}

/// ```typescript
/// readManifest(text: string): Manifest
/// ```
pub fn read_manifest(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readManifest")
}

/// ```typescript
/// callback_50_62({ errors })
/// ```
pub fn read_manifest_callback_50_62(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_62")
}

/// ```typescript
/// Alias()
/// ```
pub fn read_manifest_alias() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Alias")
}

/// ```typescript
/// Node(_key, node)
/// ```
pub fn read_manifest_node(
    _key_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "Node")
}

/// ```typescript
/// structuralEdits(manifest: Manifest, line: number, api: StructuralApi): Edit[] | string
/// ```
pub fn structural_edits(
    _manifest_1: &serde_json::Value,
    _line_2: f64,
    _api_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "structuralEdits")
}

/// ```typescript
/// nonEmptySelector(selector: unknown): boolean
/// ```
pub fn non_empty_selector(_selector_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nonEmptySelector")
}

/// ```typescript
/// disruptionBudgetEdits(spec: YAMLMap): Edit[] | string
/// ```
pub fn disruption_budget_edits(
    _spec_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "disruptionBudgetEdits")
}

/// ```typescript
/// workloadEdits(manifest: Manifest, spec: YAMLMap, kind: string): Edit[] | string
/// ```
pub fn workload_edits(
    _manifest_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
    _kind_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "workloadEdits")
}

/// ```typescript
/// callback_109_7({ key, value })
/// ```
pub fn workload_edits_callback_109_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_7")
}

/// ```typescript
/// autoscalerEdits(manifest: Manifest, spec: YAMLMap, from: string): Edit[] | string
/// ```
pub fn autoscaler_edits(
    _manifest_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
    _from_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "autoscalerEdits")
}

/// ```typescript
/// autoscalerMetricEdit(manifest: Manifest, metric: unknown): Edit | string
/// ```
pub fn autoscaler_metric_edit(
    _manifest_1: &serde_json::Value,
    _metric_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "autoscalerMetricEdit")
}

/// ```typescript
/// callback_149_56([field])
/// ```
pub fn autoscaler_metric_edit_callback_149_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_56")
}

/// ```typescript
/// resourceMetric(metric: unknown): YAMLMap | undefined
/// ```
pub fn resource_metric(
    _metric_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resourceMetric")
}

/// ```typescript
/// targetPair(resource: YAMLMap, field: string | undefined)
/// ```
pub fn target_pair(
    _resource_1: &serde_json::Value,
    _field_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetPair")
}

/// ```typescript
/// callback_165_36({ key })
/// ```
pub fn target_pair_callback_165_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_165_36")
}

/// ```typescript
/// metricTargetEdit(manifest: Manifest, start: number, value: readonly number[], [type, field]: readonly [string, string]): Edit | undefined
/// ```
pub fn metric_target_edit(
    _manifest_1: &serde_json::Value,
    _start_2: f64,
    _value_3: &[f64],
    _binding_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "metricTargetEdit")
}
