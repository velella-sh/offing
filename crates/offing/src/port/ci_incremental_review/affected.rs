//! Scaffold for `src/ci-incremental-review/affected.ts`.

const SOURCE: &str = "src/ci-incremental-review/affected.ts";

/// ```typescript
/// graphFile(path: string): boolean
/// ```
pub fn graph_file(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "graphFile")
}

/// ```typescript
/// mapping(value: unknown): Record<string, unknown>
/// ```
pub fn mapping(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mapping")
}

/// ```typescript
/// list(value: unknown): unknown[]
/// ```
pub fn list(_value_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// localTarget(uses: string, paths: ReadonlySet<string>): string
/// ```
pub fn local_target(_uses_1: &str, _paths_2: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "localTarget")
}

/// ```typescript
/// callback_50_5(candidate)
/// ```
pub fn local_target_callback_50_5(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_5")
}

/// ```typescript
/// usesTarget(uses: unknown, paths: ReadonlySet<string>): string | undefined
/// ```
pub fn uses_target(
    _uses_1: &serde_json::Value,
    _paths_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "usesTarget")
}

/// ```typescript
/// inputTargets(inputs: unknown, paths: ReadonlySet<string>): string[]
/// ```
pub fn input_targets(
    _inputs_1: &serde_json::Value,
    _paths_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "inputTargets")
}

/// ```typescript
/// callback_64_13([name])
/// ```
pub fn input_targets_callback_64_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_13")
}

/// ```typescript
/// callback_65_10([, value])
/// ```
pub fn input_targets_callback_65_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_10")
}

/// ```typescript
/// stepEdges(job: string, steps: unknown, paths: ReadonlySet<string>): Edge[]
/// ```
pub fn step_edges(
    _job_1: &str,
    _steps_2: &serde_json::Value,
    _paths_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepEdges")
}

/// ```typescript
/// callback_74_30(step)
/// ```
pub fn step_edges_callback_74_30(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_30")
}

/// ```typescript
/// callback_77_78(to)
/// ```
pub fn step_edges_callback_74_30_callback_77_78(
    _to_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_78")
}

/// ```typescript
/// fileEdges(contents: string, paths: ReadonlySet<string>): Edge[]
/// ```
pub fn file_edges(
    _contents_1: &str,
    _paths_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "fileEdges")
}

/// ```typescript
/// callback_85_56([job, value])
/// ```
pub fn file_edges_callback_85_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_56")
}

/// ```typescript
/// references({ base, head }: AffectedInput): Map<string, Edge[]>
/// ```
pub fn references(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "references")
}

/// ```typescript
/// closure(found: Set<string>, next: (path: string) => Iterable<string>): Set<string>
/// ```
pub fn closure(
    _found_1: &serde_json::Value,
    _next_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "closure")
}

/// ```typescript
/// incremental(input: AffectedInput): AffectedPlan
/// ```
pub fn incremental(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "incremental")
}

/// ```typescript
/// callback_117_37(path)
/// ```
pub fn incremental_callback_117_37(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_117_37")
}

/// ```typescript
/// callback_118_23([, out])
/// ```
pub fn incremental_callback_117_37_callback_118_23(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_23")
}

/// ```typescript
/// callback_118_45({ to })
/// ```
pub fn incremental_callback_117_37_callback_118_23_callback_118_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_45")
}

/// ```typescript
/// callback_118_75([from])
/// ```
pub fn incremental_callback_117_37_callback_118_75(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_75")
}

/// ```typescript
/// callback_121_47(path)
/// ```
pub fn incremental_callback_121_47(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_47")
}

/// ```typescript
/// callback_127_44(path)
/// ```
pub fn incremental_callback_127_44(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_44")
}

/// ```typescript
/// callback_127_86({ to })
/// ```
pub fn incremental_callback_127_44_callback_127_86(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_86")
}

/// ```typescript
/// planAffected(input: AffectedInput): AffectedPlan
/// ```
pub fn plan_affected(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planAffected")
}

/// ```typescript
/// callback_140_26(path)
/// ```
pub fn plan_affected_callback_140_26(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_140_26")
}

/// ```typescript
/// decisionScopeKey(scope: {
///   content: readonly string[];
///   contract: string;
///   offingVersion: string;
///   ebbDataVersion: string;
///   policyDigest: string;
/// }): string
/// ```
pub fn decision_scope_key(_scope_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "decisionScopeKey")
}
