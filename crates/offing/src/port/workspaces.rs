//! Scaffold for `src/workspaces.ts`.

const SOURCE: &str = "src/workspaces.ts";

/// ```typescript
/// globToRegExp(pattern: string): RegExp
/// ```
pub fn glob_to_reg_exp(_pattern_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "globToRegExp")
}

/// ```typescript
/// callback_46_20(segment, index)
/// ```
pub fn glob_to_reg_exp_callback_46_20(
    _segment_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_20")
}

/// ```typescript
/// readText(path: string): Promise<string | undefined>
/// ```
pub fn read_text(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readText")
}

/// ```typescript
/// isFile(path: string): Promise<boolean>
/// ```
pub fn is_file(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFile")
}

/// ```typescript
/// strings(value: unknown): string[]
/// ```
pub fn strings(_value_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "strings")
}

/// ```typescript
/// callback_80_39(item): item is string
/// ```
pub fn strings_callback_80_39(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_80_39")
}

/// ```typescript
/// npmWorkspacePatterns(manifest?: string, pnpm?: string, lerna?: string): string[]
/// ```
pub fn npm_workspace_patterns(
    _manifest_1: Option<&str>,
    _pnpm_2: Option<&str>,
    _lerna_3: Option<&str>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "npmWorkspacePatterns")
}

/// ```typescript
/// npmPatterns(root: string): Promise<string[]>
/// ```
pub fn npm_patterns(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "npmPatterns")
}

/// ```typescript
/// pythonPatterns(root: string): Promise<{ include: string[]; exclude: string[] }>
/// ```
pub fn python_patterns(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pythonPatterns")
}

/// ```typescript
/// segmentMatches(expected: string, actual: string): boolean
/// ```
pub fn segment_matches(_expected_1: &str, _actual_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "segmentMatches")
}

/// ```typescript
/// patternMayMatchDeeper(pattern: string, relative: string): boolean
/// ```
pub fn pattern_may_match_deeper(_pattern_1: &str, _relative_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "patternMayMatchDeeper")
}

/// ```typescript
/// mayMatchDeeper(include: readonly string[], relative: string): boolean
/// ```
pub fn may_match_deeper(_include_1: &[String], _relative_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "mayMatchDeeper")
}

/// ```typescript
/// callback_173_23(pattern)
/// ```
pub fn may_match_deeper_callback_173_23(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_23")
}

/// ```typescript
/// isWalkable(entry: Dirent): boolean
/// ```
pub fn is_walkable(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWalkable")
}

/// ```typescript
/// walkBoundReached(depth: number, visited: number, found: number): boolean
/// ```
pub fn walk_bound_reached(
    _depth_1: f64,
    _visited_2: f64,
    _found_3: f64,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "walkBoundReached")
}

/// ```typescript
/// isIncludedPath(path: string, included: readonly RegExp[], excluded: readonly RegExp[]): boolean
/// ```
pub fn is_included_path(
    _path_1: &str,
    _included_2: &[serde_json::Value],
    _excluded_3: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isIncludedPath")
}

/// ```typescript
/// callback_193_24(pattern)
/// ```
pub fn is_included_path_callback_193_24(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_24")
}

/// ```typescript
/// callback_193_75(pattern)
/// ```
pub fn is_included_path_callback_193_75(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_75")
}

/// ```typescript
/// hasMarkerFile(absolute: string, markers: readonly string[]): Promise<boolean>
/// ```
pub fn has_marker_file(_absolute_1: &str, _markers_2: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasMarkerFile")
}

/// ```typescript
/// findDirectories(root: string, markers: readonly string[], include: readonly string[], exclude: readonly string[]): Promise<string[]>
/// ```
pub fn find_directories(
    _root_1: &str,
    _markers_2: &[String],
    _include_3: &[String],
    _exclude_4: &[String],
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "findDirectories")
}

/// ```typescript
/// walk(directory: string, relative: string, depth: number): Promise<void>
/// ```
pub fn find_directories_walk(
    _directory_1: &str,
    _relative_2: &str,
    _depth_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_226_18(left, right)
/// ```
pub fn find_directories_walk_callback_226_18(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_18")
}

/// ```typescript
/// discoverNpmWorkspaces(root: string): Promise<string[]>
/// ```
pub fn discover_npm_workspaces(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "discoverNpmWorkspaces")
}

/// ```typescript
/// callback_245_35(pattern)
/// ```
pub fn discover_npm_workspaces_callback_245_35(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_245_35")
}

/// ```typescript
/// callback_246_35(pattern)
/// ```
pub fn discover_npm_workspaces_callback_246_35(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_246_35")
}

/// ```typescript
/// callback_246_77(pattern)
/// ```
pub fn discover_npm_workspaces_callback_246_77(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_246_77")
}

/// ```typescript
/// discoverPythonWorkspaces(root: string): Promise<string[]>
/// ```
pub fn discover_python_workspaces(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "discoverPythonWorkspaces")
}

/// ```typescript
/// usagesOwnedBy<Usage extends { location: { path: string } }>(usages: readonly Usage[], directory: string, projectDirectories: readonly string[]): Usage[]
/// ```
pub fn usages_owned_by(
    _usages_1: &[serde_json::Value],
    _directory_2: &str,
    _project_directories_3: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "usagesOwnedBy")
}

/// ```typescript
/// owner(path: string): string
/// ```
pub fn usages_owned_by_owner(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "owner")
}

/// ```typescript
/// callback_273_24(usage)
/// ```
pub fn usages_owned_by_callback_273_24(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_24")
}
