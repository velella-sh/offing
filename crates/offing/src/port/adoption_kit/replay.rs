//! Scaffold for `src/adoption-kit/replay.ts`.

const SOURCE: &str = "src/adoption-kit/replay.ts";

/// ```typescript
/// attachReplay(value: unknown, provenance: AdoptionProvenance)
/// ```
pub fn attach_replay(
    _value_1: &serde_json::Value,
    _provenance_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "attachReplay")
}
