//! Scaffold for `src/instruction-audit/classify.ts`.

const SOURCE: &str = "src/instruction-audit/classify.ts";

/// ```typescript
/// shellTokens(command: string): string[]
/// ```
pub fn shell_tokens(_command_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "shellTokens")
}

/// ```typescript
/// callback_20_10(token)
/// ```
pub fn shell_tokens_callback_20_10(
    _token_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_10")
}

/// ```typescript
/// installInputs(tokens: string[]): GuardPackage[]
/// ```
pub fn install_inputs(_tokens_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "installInputs")
}

/// ```typescript
/// callback_29_32(arg)
/// ```
pub fn install_inputs_callback_29_32(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_32")
}

/// ```typescript
/// callback_30_23(arg)
/// ```
pub fn install_inputs_callback_30_23(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_23")
}

/// ```typescript
/// callback_33_47(arg)
/// ```
pub fn install_inputs_callback_33_47(
    _arg_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_47")
}

/// ```typescript
/// shellInstructions(content: string, location: Location): Instruction[]
/// ```
pub fn shell_instructions(
    _content_1: &str,
    _location_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "shellInstructions")
}

/// ```typescript
/// callback_55_23(dependency)
/// ```
pub fn shell_instructions_callback_55_23(
    _dependency_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_23")
}

/// ```typescript
/// classifyInstruction(block: AnswerBlock): Instruction[]
/// ```
pub fn classify_instruction(
    _block_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "classifyInstruction")
}

/// ```typescript
/// callback_67_44(literal, index)
/// ```
pub fn classify_instruction_callback_67_44(
    _literal_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_44")
}
