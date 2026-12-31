//! Scaffold for `src/forecast-tool/parse-workflow.ts`.

const SOURCE: &str = "src/forecast-tool/parse-workflow.ts";

/// ```typescript
/// actionRef(step: YAMLMap, path: string, lines: LineCounter, versions: ActionVersions): Reference | undefined
/// ```
pub fn action_ref(
    _step_1: &serde_json::Value,
    _path_2: &str,
    _lines_3: &serde_json::Value,
    _versions_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "actionRef")
}

/// ```typescript
/// pythonRefs(step: YAMLMap, job: YAMLMap, path: string, lines: LineCounter): Reference[]
/// ```
pub fn python_refs(
    _step_1: &serde_json::Value,
    _job_2: &serde_json::Value,
    _path_3: &str,
    _lines_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonRefs")
}

/// ```typescript
/// callback_34_61(item)
/// ```
pub fn python_refs_callback_34_61(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_61")
}

/// ```typescript
/// parseWorkflow(contents: string, path = "workflow.yml", versions: ActionVersions = new Map()): Reference[]
/// ```
pub fn parse_workflow(
    _contents_1: &str,
    _path_2: Option<&serde_json::Value>,
    _versions_3: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseWorkflow")
}
