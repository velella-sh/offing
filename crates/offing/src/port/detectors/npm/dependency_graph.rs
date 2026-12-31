//! Scaffold for `src/detectors/npm/dependency-graph.ts`.

const SOURCE: &str = "src/detectors/npm/dependency-graph.ts";

/// ```typescript
/// shortestDependencyPath(graph: DependencyGraph, direct: Iterable<string>, target: string): string[] | undefined
/// ```
pub fn shortest_dependency_path(
    _graph_1: &serde_json::Value,
    _direct_2: &serde_json::Value,
    _target_3: &str,
) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "shortestDependencyPath")
}
