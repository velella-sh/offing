//! Scaffold for `src/adoption-kit/eligibility.ts`.

const SOURCE: &str = "src/adoption-kit/eligibility.ts";

/// ```typescript
/// contributionRestricted(root: string): Promise<boolean>
/// ```
pub fn contribution_restricted(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "contributionRestricted")
}

/// ```typescript
/// callback_11_59(path)
/// ```
pub fn contribution_restricted_callback_11_59(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_11_59")
}

/// ```typescript
/// callback_12_24(text)
/// ```
pub fn contribution_restricted_callback_12_24(
    _text_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_24")
}

/// ```typescript
/// ineligible(state: InstallationState, restricted: boolean, duplicate: boolean): Exclude<AdoptionDecision, { status: "ready" }> | undefined
/// ```
pub fn ineligible(
    _state_1: &serde_json::Value,
    _restricted_2: bool,
    _duplicate_3: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ineligible")
}

/// ```typescript
/// selectEvidence(scan: ScanResult): ProposalEvidence | undefined
/// ```
pub fn select_evidence(
    _scan_1: &crate::types::ScanResult,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "selectEvidence")
}

/// ```typescript
/// callback_29_33({ url })
/// ```
pub fn select_evidence_callback_29_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_33")
}
