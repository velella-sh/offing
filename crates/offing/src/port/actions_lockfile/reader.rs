//! Scaffold for `src/actions-lockfile/reader.ts`.

const SOURCE: &str = "src/actions-lockfile/reader.ts";

/// ```typescript
/// canonicalPin(value: string): string | undefined
/// ```
pub fn canonical_pin(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "canonicalPin")
}

/// ```typescript
/// readPins(node: unknown): Set<string> | undefined
/// ```
pub fn read_pins(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPins")
}

/// ```typescript
/// readWorkflows(node: unknown): Map<string, Set<string>> | undefined
/// ```
pub fn read_workflows(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readWorkflows")
}

/// ```typescript
/// numericId(value: unknown): number | undefined
/// ```
pub fn numeric_id(_value_1: &serde_json::Value) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "numericId")
}

/// ```typescript
/// commitLocation(node: unknown, lines: LineCounter): { commit: string; line: number } | undefined
/// ```
pub fn commit_location(
    _node_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "commitLocation")
}

/// ```typescript
/// validHostname(value: unknown): value is string | undefined
/// ```
pub fn valid_hostname(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validHostname")
}

/// ```typescript
/// readEntry(node: YAMLMap, lines: LineCounter): LockEntry | undefined
/// ```
pub fn read_entry(
    _node_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readEntry")
}

/// ```typescript
/// readDependencies(node: unknown, lines: LineCounter): Map<string, LockEntry> | undefined
/// ```
pub fn read_dependencies(
    _node_1: &serde_json::Value,
    _lines_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readDependencies")
}

/// ```typescript
/// parseActionsLockfile(contents: string | undefined): ActionsLockfile
/// ```
pub fn parse_actions_lockfile(_contents_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseActionsLockfile")
}

/// ```typescript
/// callback_118_7({ key })
/// ```
pub fn parse_actions_lockfile_callback_118_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_7")
}
