//! Scaffold for `src/adoption-kit/artifacts.ts`.

const SOURCE: &str = "src/adoption-kit/artifacts.ts";

/// ```typescript
/// json(value: unknown): string
/// ```
pub fn json(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "json")
}

/// ```typescript
/// patch({ path, before, after }: WorkflowEdit): string
/// ```
pub fn patch(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "patch")
}

/// ```typescript
/// callback_33_18(line)
/// ```
pub fn patch_callback_33_18(_line_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_18")
}

/// ```typescript
/// callback_34_20(line)
/// ```
pub fn patch_callback_34_20(_line_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_20")
}

/// ```typescript
/// provenanceText({ provenance: { base, engineVersion, ebbDataVersion } }: AdoptionProposal): string
/// ```
pub fn provenance_text(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "provenanceText")
}

/// ```typescript
/// writtenByOffing(path: string): Promise<boolean>
/// ```
pub fn written_by_offing(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "writtenByOffing")
}

/// ```typescript
/// clearPreviousProposal(output: string): Promise<void>
/// ```
pub fn clear_previous_proposal(_output_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "clearPreviousProposal")
}

/// ```typescript
/// callback_58_38(name)
/// ```
pub fn clear_previous_proposal_callback_58_38(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_38")
}

/// ```typescript
/// callback_61_46(name)
/// ```
pub fn clear_previous_proposal_callback_61_46(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_46")
}

/// ```typescript
/// callback_67_31(name)
/// ```
pub fn clear_previous_proposal_callback_67_31(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_31")
}

/// ```typescript
/// writeProposal(output: string, proposal: AdoptionProposal, replay?: unknown): Promise<void>
/// ```
pub fn write_proposal(
    _output_1: &str,
    _proposal_2: &serde_json::Value,
    _replay_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "writeProposal")
}
