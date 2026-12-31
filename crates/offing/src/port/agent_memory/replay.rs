//! Scaffold for `src/agent-memory/replay.ts`.

const SOURCE: &str = "src/agent-memory/replay.ts";

/// ```typescript
/// replayEvents(root: string, events: readonly AgentEvent[], options: StoreOptions = {})
/// ```
pub fn replay_events(
    _root_1: &str,
    _events_2: &[serde_json::Value],
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "replayEvents")
}
