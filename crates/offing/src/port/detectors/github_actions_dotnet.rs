//! Scaffold for `src/detectors/github-actions-dotnet.ts`.

const SOURCE: &str = "src/detectors/github-actions-dotnet.ts";

/// ```typescript
/// entriesOf(node: Scalar, scope: InputScope): SetupDotnetVersion[]
/// ```
pub fn entries_of(
    _node_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "entriesOf")
}

/// ```typescript
/// callback_39_44({ value: text, line, combinations })
/// ```
pub fn entries_of_callback_39_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_44")
}

/// ```typescript
/// callback_40_30(raw, index)
/// ```
pub fn entries_of_callback_39_44_callback_40_30(
    _raw_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_30")
}

/// ```typescript
/// stepVersions(step: unknown, scope: InputScope): SetupDotnetVersion[]
/// ```
pub fn step_versions(
    _step_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepVersions")
}

/// ```typescript
/// jobVersions(job: YAMLMap, scope: InputScope): SetupDotnetVersion[]
/// ```
pub fn job_versions(
    _job_1: &serde_json::Value,
    _scope_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "jobVersions")
}

/// ```typescript
/// callback_73_30(step)
/// ```
pub fn job_versions_callback_73_30(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_30")
}

/// ```typescript
/// setupDotnetVersions(contents: string): SetupDotnetVersion[]
/// ```
pub fn setup_dotnet_versions(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "setupDotnetVersions")
}

/// ```typescript
/// callback_84_48({ key, value })
/// ```
pub fn setup_dotnet_versions_callback_84_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_48")
}

/// ```typescript
/// callback_87_42(entry)
/// ```
pub fn setup_dotnet_versions_callback_84_48_callback_87_42(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_42")
}

/// ```typescript
/// classifyDotnetVersion(value: string): DotnetVersionClass
/// ```
pub fn classify_dotnet_version(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyDotnetVersion")
}
