//! Scaffold for `src/detectors/python/parse-pyproject.ts`.

const SOURCE: &str = "src/detectors/python/parse-pyproject.ts";

/// ```typescript
/// addRequirementList(target: Map<string, DirectDependency>, path: string, contents: string, values: unknown, resolved: ResolvedVersions): void
/// ```
pub fn add_requirement_list(
    _target_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
    _values_4: &serde_json::Value,
    _resolved_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addRequirementList")
}

/// ```typescript
/// collectPyprojectDependencies(path: string, contents: string, document: UnknownRecord, target: Map<string, DirectDependency>, resolved: ResolvedVersions): void
/// ```
pub fn collect_pyproject_dependencies(
    _path_1: &str,
    _contents_2: &str,
    _document_3: &serde_json::Value,
    _target_4: &serde_json::Value,
    _resolved_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPyprojectDependencies")
}

/// ```typescript
/// addPoetryTable(value: unknown): void
/// ```
pub fn collect_pyproject_dependencies_add_poetry_table(
    _value_1: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addPoetryTable")
}

/// ```typescript
/// poetryPythonLine(contents: string): number
/// ```
pub fn poetry_python_line(_contents_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "poetryPythonLine")
}

/// ```typescript
/// callback_62_33(line)
/// ```
pub fn poetry_python_line_callback_62_33(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_33")
}

/// ```typescript
/// collectPyprojectRuntime(path: string, contents: string, document: UnknownRecord): Declaration[]
/// ```
pub fn collect_pyproject_runtime(
    _path_1: &str,
    _contents_2: &str,
    _document_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectPyprojectRuntime")
}
