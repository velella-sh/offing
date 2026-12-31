//! Scaffold for `src/adoption-kit/index.ts`.

const SOURCE: &str = "src/adoption-kit/index.ts";

/// ```typescript
/// eligibleDecision(root: string, base: string, options: ProposalOptions, mode: InstallationMode = "observe"): Promise<AdoptionDecision>
/// ```
pub fn eligible_decision(
    _root_1: &str,
    _base_2: &str,
    _options_3: &serde_json::Value,
    _mode_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "eligibleDecision")
}

/// ```typescript
/// buildAdoptionProposal(root: string, base: string, options: ProposalOptions = {}): Promise<AdoptionProposal>
/// ```
pub fn build_adoption_proposal(
    _root_1: &str,
    _base_2: &str,
    _options_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildAdoptionProposal")
}

/// ```typescript
/// proposeLocal(root: string, build = buildAdoptionProposal): Promise<AdoptionProposal>
/// ```
pub fn propose_local(
    _root_1: &str,
    _build_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposeLocal")
}

/// ```typescript
/// callback_79_56(directory)
/// ```
pub fn propose_local_callback_79_56(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_56")
}

/// ```typescript
/// proposeRemote(host: FleetHost, name: string): Promise<AdoptionProposal>
/// ```
pub fn propose_remote(
    _host_1: &serde_json::Value,
    _name_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposeRemote")
}

/// ```typescript
/// callback_89_63(root)
/// ```
pub fn propose_remote_callback_89_63(
    _root_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_63")
}
