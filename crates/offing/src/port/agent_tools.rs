//! Scaffold for `src/agent-tools.ts`.

const SOURCE: &str = "src/agent-tools.ts";

/// ```typescript
/// repositoryKey(root: string): string
/// ```
pub fn repository_key(_root_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "repositoryKey")
}

/// ```typescript
/// new(findingId: string)
/// ```
pub fn finding_not_observed_error_new(_finding_id_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// scan(repositoryPath = ".", baselinePath?: string): Promise<ScanResult>
/// ```
pub fn offing_agent_tools_scan(
    _repository_path_1: Option<&serde_json::Value>,
    _baseline_path_2: Option<&str>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// imageLineage(repositoryPath: string): Promise<ImageLineage>
/// ```
pub fn offing_agent_tools_image_lineage(
    _repository_path_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "imageLineage")
}

/// ```typescript
/// forecast(repositoryPath: string, months: number, asOf: string | undefined): Promise<RepositoryForecast>
/// ```
pub fn offing_agent_tools_forecast(
    _repository_path_1: &str,
    _months_2: f64,
    _as_of_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "forecast")
}

/// ```typescript
/// list(repositoryPath = "."): Promise<DeprecationList>
/// ```
pub fn offing_agent_tools_list(
    _repository_path_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// callback_121_41(finding)
/// ```
pub fn offing_agent_tools_list_callback_121_41(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_41")
}

/// ```typescript
/// callback_129_79(usage)
/// ```
pub fn offing_agent_tools_list_callback_121_41_callback_129_79(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_79")
}

/// ```typescript
/// explain(findingId: string, repositoryPath = "."): Promise<Finding>
/// ```
pub fn offing_agent_tools_explain(
    _finding_id_1: &str,
    _repository_path_2: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::Finding> {
    crate::stub(SOURCE, "explain")
}

/// ```typescript
/// callback_136_42(candidate)
/// ```
pub fn offing_agent_tools_explain_callback_136_42(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_136_42")
}

/// ```typescript
/// context(findingId: string, repositoryPath = "."): Promise<MigrationPacket>
/// ```
pub fn offing_agent_tools_context(
    _finding_id_1: &str,
    _repository_path_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "context")
}

/// ```typescript
/// verify(findingId: string, repositoryPath = "."): Promise<MigrationVerification>
/// ```
pub fn offing_agent_tools_verify(
    _finding_id_1: &str,
    _repository_path_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "verify")
}

/// ```typescript
/// callback_154_7(finding)
/// ```
pub fn offing_agent_tools_verify_callback_154_7(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_7")
}

/// ```typescript
/// callback_167_7(command, index, commands)
/// ```
pub fn offing_agent_tools_verify_callback_167_7(
    _command_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _commands_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_7")
}

/// ```typescript
/// callback_167_56(candidate)
/// ```
pub fn offing_agent_tools_verify_callback_167_7_callback_167_56(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_56")
}

/// ```typescript
/// observedFindings(): ObservedFinding[]
/// ```
pub fn offing_agent_tools_observed_findings() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "observedFindings")
}

/// ```typescript
/// callback_191_16([root, findings])
/// ```
pub fn offing_agent_tools_observed_findings_callback_191_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_191_16")
}

/// ```typescript
/// callback_192_36(finding)
/// ```
pub fn offing_agent_tools_observed_findings_callback_191_16_callback_192_36(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_36")
}

/// ```typescript
/// callback_199_9(left, right)
/// ```
pub fn offing_agent_tools_observed_findings_callback_199_9(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_199_9")
}

/// ```typescript
/// observedFinding(key: string, findingId: string): ObservedFinding | undefined
/// ```
pub fn offing_agent_tools_observed_finding(
    _key_1: &str,
    _finding_id_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "observedFinding")
}

/// ```typescript
/// callback_205_41(entry)
/// ```
pub fn offing_agent_tools_observed_finding_callback_205_41(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_41")
}

/// ```typescript
/// remember(result: ScanResult): Promise<ScanResult>
/// ```
pub fn offing_agent_tools_remember(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "remember")
}
