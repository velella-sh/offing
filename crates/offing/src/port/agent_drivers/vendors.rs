//! Scaffold for `src/agent-drivers/vendors.ts`.

const SOURCE: &str = "src/agent-drivers/vendors.ts";

/// ```typescript
/// accepts(version)
/// ```
pub fn accepts(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "accepts")
}

/// ```typescript
/// invoke(promptFile, input)
/// ```
pub fn invoke(
    _prompt_file_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invoke")
}

/// ```typescript
/// accepts(version)
/// ```
pub fn accepts_2(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "accepts")
}

/// ```typescript
/// invoke(promptFile, input)
/// ```
pub fn invoke_2(
    _prompt_file_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invoke")
}

/// ```typescript
/// accepts(version)
/// ```
pub fn accepts_3(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "accepts")
}

/// ```typescript
/// invoke(promptFile)
/// ```
pub fn invoke_3(_prompt_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invoke")
}

/// ```typescript
/// accepts(version)
/// ```
pub fn accepts_4(_version_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "accepts")
}

/// ```typescript
/// invoke(promptFile, input)
/// ```
pub fn invoke_4(
    _prompt_file_1: &serde_json::Value,
    _input_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invoke")
}

/// ```typescript
/// callback_138_49(file)
/// ```
pub fn invoke_callback_138_49(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_49")
}

/// ```typescript
/// versionOf(binary: string): Promise<string | null>
/// ```
pub fn version_of(_binary_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "versionOf")
}

/// ```typescript
/// changedFiles(cwd: string): Promise<string[]>
/// ```
pub fn changed_files(_cwd_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "changedFiles")
}

/// ```typescript
/// callback_156_10(entry)
/// ```
pub fn changed_files_callback_156_10(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_10")
}

/// ```typescript
/// checkProjectConfig(root: string, filenames: readonly string[]): Promise<void>
/// ```
pub fn check_project_config(_root_1: &str, _filenames_2: &[String]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkProjectConfig")
}

/// ```typescript
/// callback_162_55(error: unknown)
/// ```
pub fn check_project_config_callback_162_55(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_55")
}

/// ```typescript
/// vendorDriver(name: string, vendor: Vendor): AgentDriver
/// ```
pub fn vendor_driver(
    _name_1: &str,
    _vendor_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "vendorDriver")
}

/// ```typescript
/// version()
/// ```
pub fn vendor_driver_version() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "version")
}

/// ```typescript
/// detect()
/// ```
pub fn vendor_driver_detect() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detect")
}

/// ```typescript
/// run(input)
/// ```
pub fn vendor_driver_run(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_185_34({ promptFile, env })
/// ```
pub fn vendor_driver_run_callback_185_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_185_34")
}

/// ```typescript
/// callback_198_26(file)
/// ```
pub fn vendor_driver_run_callback_185_34_callback_198_26(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_198_26")
}

/// ```typescript
/// callback_207_61([name, vendor])
/// ```
pub fn callback_207_61(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_61")
}

/// ```typescript
/// parseProposalOutput(stdout: string)
/// ```
pub fn parse_proposal_output(_stdout_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseProposalOutput")
}

/// ```typescript
/// proposalArgs(limit: Limits): string[]
/// ```
pub fn proposal_args(_limit_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "proposalArgs")
}

/// ```typescript
/// proposeClaudeEdits(prompt: string, limit: Limits, key: string, path: string | undefined)
/// ```
pub fn propose_claude_edits(
    _prompt_1: &str,
    _limit_2: &serde_json::Value,
    _key_3: &str,
    _path_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "proposeClaudeEdits")
}
