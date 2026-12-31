//! Scaffold for `src/answer-check/contracts.ts`.

const SOURCE: &str = "src/answer-check/contracts.ts";

/// ```typescript
/// answerSourceLine(block: AnswerBlock, localLine: number): number
/// ```
pub fn answer_source_line(
    _block_1: &serde_json::Value,
    _local_line_2: f64,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "answerSourceLine")
}
