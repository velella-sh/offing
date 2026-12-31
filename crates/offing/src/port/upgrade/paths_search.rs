//! Scaffold for `src/upgrade/paths-search.ts`.

const SOURCE: &str = "src/upgrade/paths-search.ts";

/// ```typescript
/// jointChanges(domains: readonly Domain[], simultaneous: readonly UpgradePathSimultaneousChange[]): Joint[]
/// ```
pub fn joint_changes(
    _domains_1: &[serde_json::Value],
    _simultaneous_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jointChanges")
}

/// ```typescript
/// callback_48_27(change)
/// ```
pub fn joint_changes_callback_48_27(
    _change_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_27")
}

/// ```typescript
/// callback_50_31(purl)
/// ```
pub fn joint_changes_callback_48_27_callback_50_31(
    _purl_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_31")
}

/// ```typescript
/// callback_51_39(domain)
/// ```
pub fn joint_changes_callback_48_27_callback_50_31_callback_51_39(
    _domain_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_39")
}

/// ```typescript
/// releaseLine(version: string, segment: "major" | "minor"): string
/// ```
pub fn release_line(_version_1: &str, _segment_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "releaseLine")
}

/// ```typescript
/// skippedRelease(domain: Domain, current: string, version: string): string | undefined
/// ```
pub fn skipped_release(
    _domain_1: &serde_json::Value,
    _current_2: &str,
    _version_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "skippedRelease")
}

/// ```typescript
/// callback_72_5(other)
/// ```
pub fn skipped_release_callback_72_5(
    _other_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_5")
}

/// ```typescript
/// movesForward(domain: Domain, current: string, version: string): boolean
/// ```
pub fn moves_forward(
    _domain_1: &serde_json::Value,
    _current_2: &str,
    _version_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "movesForward")
}

/// ```typescript
/// forward(context: SearchContext, index: number, tuple: readonly string[]): string[]
/// ```
pub fn forward(
    _context_1: &serde_json::Value,
    _index_2: f64,
    _tuple_3: &[String],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "forward")
}

/// ```typescript
/// callback_89_33(version)
/// ```
pub fn forward_callback_89_33(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_33")
}

/// ```typescript
/// replaceAt(tuple: readonly string[], index: number, version: string): string[]
/// ```
pub fn replace_at(
    _tuple_1: &[String],
    _index_2: f64,
    _version_3: &str,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "replaceAt")
}

/// ```typescript
/// neighbors(context: SearchContext, tuple: readonly string[]): Generator<Edge>
/// ```
pub fn neighbors(
    _context_1: &serde_json::Value,
    _tuple_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "neighbors")
}

/// ```typescript
/// callback_123_33(next)
/// ```
pub fn neighbors_callback_123_33(
    _next_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_33")
}

/// ```typescript
/// callback_123_56(version)
/// ```
pub fn neighbors_callback_123_33_callback_123_56(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_123_56")
}

/// ```typescript
/// checkTargets(domains: readonly Domain[], block: Block): boolean
/// ```
pub fn check_targets(
    _domains_1: &[serde_json::Value],
    _block_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "checkTargets")
}

/// ```typescript
/// ascending(values: ReadonlySet<number>): number[]
/// ```
pub fn ascending(_values_1: &serde_json::Value) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "ascending")
}

/// ```typescript
/// callback_147_79(a, b)
/// ```
pub fn ascending_callback_147_79(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_79")
}

/// ```typescript
/// expand(context: SearchContext, state: State, frontier: Frontier): boolean
/// ```
pub fn expand(
    _context_1: &serde_json::Value,
    _state_2: &serde_json::Value,
    _frontier_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "expand")
}

/// ```typescript
/// search(context: SearchContext, origin: State, published: boolean): SearchOutcome
/// ```
pub fn search(
    _context_1: &serde_json::Value,
    _origin_2: &serde_json::Value,
    _published_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "search")
}

/// ```typescript
/// reached({ tuple }: State)
/// ```
pub fn search_reached(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reached")
}

/// ```typescript
/// callback_179_27(domain, index)
/// ```
pub fn search_reached_callback_179_27(
    _domain_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_27")
}

/// ```typescript
/// selectionsOf(domains: readonly Domain[], tuple: readonly string[]): UpgradePathSelection[]
/// ```
pub fn selections_of(
    _domains_1: &[serde_json::Value],
    _tuple_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "selectionsOf")
}

/// ```typescript
/// callback_197_22(domain, index)
/// ```
pub fn selections_of_callback_197_22(
    _domain_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_197_22")
}

/// ```typescript
/// stepOf(context: SearchContext, from: readonly string[], to: readonly string[], edge: Edge): UpgradePathStep
/// ```
pub fn step_of(
    _context_1: &serde_json::Value,
    _from_2: &[String],
    _to_3: &[String],
    _edge_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stepOf")
}

/// ```typescript
/// callback_202_38(index)
/// ```
pub fn step_of_callback_202_38(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_38")
}

/// ```typescript
/// callback_211_31(index)
/// ```
pub fn step_of_callback_211_31(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_211_31")
}

/// ```typescript
/// toPath(context: SearchContext, goal: State): Omit<UpgradePath, "objectives">
/// ```
pub fn to_path(
    _context_1: &serde_json::Value,
    _goal_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toPath")
}

/// ```typescript
/// callback_223_52(index)
/// ```
pub fn to_path_callback_223_52(
    _index_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_52")
}

/// ```typescript
/// depth(state: State): number
/// ```
pub fn depth(_state_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "depth")
}

/// ```typescript
/// size(state: State): number
/// ```
pub fn size(_state_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "size")
}

/// ```typescript
/// rankPaths(context: SearchContext, goals: readonly State[]): UpgradePath[]
/// ```
pub fn rank_paths(
    _context_1: &serde_json::Value,
    _goals_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rankPaths")
}

/// ```typescript
/// best(first: (state: State) => number, then: (state: State) => number)
/// ```
pub fn rank_paths_best(
    _first_1: &serde_json::Value,
    _then_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "best")
}

/// ```typescript
/// callback_239_23(a, b)
/// ```
pub fn rank_paths_best_callback_239_23(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_239_23")
}
