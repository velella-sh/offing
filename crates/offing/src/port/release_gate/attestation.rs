//! Scaffold for `src/release-gate/attestation.ts`.

const SOURCE: &str = "src/release-gate/attestation.ts";

/// ```typescript
/// localFile(file: string): Promise<string>
/// ```
pub fn local_file(_file_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "localFile")
}

/// ```typescript
/// verifiedStatement(bundle: string, trust: AttestationTrust, artifact: string): Promise<unknown>
/// ```
pub fn verified_statement(
    _bundle_1: &str,
    _trust_2: &serde_json::Value,
    _artifact_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verifiedStatement")
}

/// ```typescript
/// attestedComponent(identity: ComponentIdentity, bundle: string): LifecycleObservation
/// ```
pub fn attested_component(
    _identity_1: &serde_json::Value,
    _bundle_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "attestedComponent")
}

/// ```typescript
/// attestationObservations(bundle: string, trust: AttestationTrust, asOf: string): Promise<LifecycleObservation[]>
/// ```
pub fn attestation_observations(
    _bundle_1: &str,
    _trust_2: &serde_json::Value,
    _as_of_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "attestationObservations")
}

/// ```typescript
/// callback_101_49(identity)
/// ```
pub fn attestation_observations_callback_101_49(
    _identity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_49")
}

/// ```typescript
/// callback_104_31({ ruleId, event, date, sources })
/// ```
pub fn attestation_observations_callback_101_49_callback_104_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_31")
}

/// ```typescript
/// callback_109_40(identity)
/// ```
pub fn attestation_observations_callback_109_40(
    _identity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_40")
}
