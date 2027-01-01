//! Port of `src/answer-check/contracts.ts`.

use serde::{Deserialize, Serialize};

pub const MAX_ANSWER_BYTES: usize = 1_000_000;
pub const MAX_ANSWER_BLOCKS: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerBlock {
    /// One-based ordinal in document order.
    pub number: usize,
    pub kind: String,
    /// Original one-based line at the opening fence or the inline example.
    pub line: i64,
    /// For fenced content, the next line after the opening fence. Otherwise the source line itself.
    pub content_line: i64,
    pub sections: Vec<String>,
    pub historical: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub virtual_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Ephemeral scanner input. Shared reports omit this field.
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerExtraction {
    pub blocks: Vec<AnswerBlock>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<String>,
}

/// Maps a one-based local line to the original document.
pub fn answer_source_line(block: &AnswerBlock, local_line: i64) -> i64 {
    block.content_line + local_line - 1
}
