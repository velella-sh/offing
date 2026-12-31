//! Scaffold for `src/answer-check/index.ts`.

const SOURCE: &str = "src/answer-check/index.ts";

/// ```typescript
/// countBlocks(blocks: AnswerBlockReport[]): AnswerReport["counts"]
/// ```
pub fn count_blocks(_blocks_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "countBlocks")
}

/// ```typescript
/// callback_11_21({ outcome })
/// ```
pub fn count_blocks_callback_11_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_11_21")
}

/// ```typescript
/// callback_12_27({ outcome })
/// ```
pub fn count_blocks_callback_12_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_27")
}

/// ```typescript
/// callback_13_21({ outcome })
/// ```
pub fn count_blocks_callback_13_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_21")
}

/// ```typescript
/// callback_14_21({ outcome })
/// ```
pub fn count_blocks_callback_14_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_14_21")
}

/// ```typescript
/// checkAnswer(content: string, scanners?: AnswerScanners): Promise<AnswerReport>
/// ```
pub fn check_answer(
    _content_1: &str,
    _scanners_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkAnswer")
}
