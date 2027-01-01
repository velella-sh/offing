//! Port of `src/answer-check/extract.ts`.

use crate::port::offing_error::{js_is_whitespace, js_trim, js_trim_start};
use regex::Regex;
use std::sync::LazyLock;

use super::contracts::{AnswerBlock, AnswerExtraction, MAX_ANSWER_BLOCKS, MAX_ANSWER_BYTES};
use super::virtual_path::{VirtualPath, split_lines, virtual_path};

const SHELLS: [&str; 6] = ["sh", "shell", "bash", "zsh", "console", "shell-session"];

static HEADING_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^ {0,3}(#{1,6})\s+(.*?)(?:\s+#+)?\s*$").expect("heading pattern")
});
static NEGATIVE_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:\b(?:historical|legacy example|previously|used to|negative example|do not use|avoid this|before migration|obsolete example)\b|\bbad example\b)",
    )
    .expect("negative pattern")
});
static LOOKS_ACTIONABLE_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\$\s+)?(?:npm|pnpm|yarn|bun|pip3?|uv|nvm|pyenv)\s+")
        .expect("actionable pattern")
});
static PROSE_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:install|upgrade|require)\b.*\b(?:npm|pip|node(?:\.js)?|python)\b")
        .expect("prose pattern")
});

#[derive(Clone, Debug)]
struct Fence {
    marker: String,
    label: String,
    line: i64,
    sections: Vec<String>,
    historical: bool,
    content: Vec<String>,
}

fn slice_utf16(text: &str, limit: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().take(limit).collect();
    String::from_utf16_lossy(&units)
}

fn starts_fence(literal: &str, line: i64, sections: &[String], historical: bool) -> Option<Fence> {
    let bytes = literal.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && index < 3 && bytes[index] == b' ' {
        index += 1;
    }
    if index >= bytes.len() {
        return None;
    }
    let marker_character = bytes[index];
    if marker_character != b'`' && marker_character != b'~' {
        return None;
    }
    let marker_start = index;
    while index < bytes.len() && bytes[index] == marker_character {
        index += 1;
    }
    if index - marker_start < 3 {
        return None;
    }
    let marker = literal[marker_start..index].to_owned();
    let label = js_trim(&literal[index..]).to_owned();
    if marker.starts_with('`') && label.contains('`') {
        return None;
    }
    Some(Fence {
        marker,
        label,
        line,
        sections: sections.to_vec(),
        historical,
        content: Vec::new(),
    })
}

fn closes_fence(line: &str, marker: &str) -> bool {
    let bytes = line.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && index < 3 && bytes[index] == b' ' {
        index += 1;
    }
    if index >= bytes.len() {
        return false;
    }
    let character = bytes[index];
    if character != b'`' && character != b'~' {
        return false;
    }
    let start = index;
    while index < bytes.len() && bytes[index] == character {
        index += 1;
    }
    let length = index - start;
    if length < 3 {
        return false;
    }
    if !line[index..].chars().all(js_is_whitespace) {
        return false;
    }
    marker.as_bytes().first() == Some(&character) && length >= marker.len()
}

fn label_tokens(label: &str) -> Vec<&str> {
    let trimmed = js_trim(label);
    if trimmed.is_empty() {
        return vec![""];
    }
    trimmed
        .split(|character: char| js_is_whitespace(character))
        .filter(|token| !token.is_empty())
        .collect()
}

fn fenced_block(fence: &Fence, closed: bool) -> AnswerBlock {
    let content = fence.content.join("\n");
    let tokens = label_tokens(&fence.label);
    let language = tokens.first().copied().unwrap_or("").to_lowercase();
    let label = tokens.get(1).copied();
    let extra = tokens.get(2).copied();
    let mut block = AnswerBlock {
        number: 0,
        kind: String::new(),
        line: fence.line,
        content_line: fence.line + 1,
        sections: fence.sections.clone(),
        historical: fence.historical,
        language: Some(language.clone()),
        virtual_path: None,
        reason: None,
        content,
    };
    if !closed {
        block.kind = "unavailable".to_owned();
        block.reason = Some("unclosed-fence".to_owned());
        return block;
    }
    if js_trim(&block.content).is_empty() {
        block.kind = "unavailable".to_owned();
        block.reason = Some("empty-block".to_owned());
        return block;
    }
    if SHELLS.contains(&language.as_str()) {
        block.kind = "shell".to_owned();
        return block;
    }
    if extra.is_some() {
        block.kind = "unavailable".to_owned();
        block.reason = Some("invalid-virtual-path".to_owned());
        return block;
    }
    match virtual_path(&language, label, &block.content) {
        VirtualPath::Reason(reason) => {
            block.kind = "unavailable".to_owned();
            block.reason = Some(reason);
        }
        VirtualPath::Path(path) => {
            block.kind = "typed".to_owned();
            block.virtual_path = Some(path);
        }
    }
    block
}

fn inline_code_snippets(content: &str) -> Vec<&str> {
    let bytes = content.as_bytes();
    let mut snippets = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'`' {
            index += 1;
            continue;
        }
        let run_start = index;
        while index < bytes.len() && bytes[index] == b'`' {
            index += 1;
        }
        let run_length = index - run_start;
        let content_start = index;
        if content_start >= bytes.len() {
            break;
        }
        let mut closing = content_start;
        while closing < bytes.len() && bytes[closing] != b'`' {
            closing += 1;
        }
        if closing >= bytes.len() {
            break;
        }
        let mut closing_end = closing;
        while closing_end < bytes.len() && bytes[closing_end] == b'`' {
            closing_end += 1;
        }
        let closing_length = closing_end - closing;
        if closing_length >= run_length {
            snippets.push(&content[content_start..closing]);
            index = closing + run_length;
        } else {
            // The regex engine retries a failed run one code unit later, where a shorter run can
            // still match its own backreference.
            index = run_start + 1;
        }
    }
    snippets
}

fn inline_blocks(
    content: &str,
    line: i64,
    sections: &[String],
    historical: bool,
) -> Vec<AnswerBlock> {
    let base = |kind: &str, block_content: String| AnswerBlock {
        number: 0,
        kind: kind.to_owned(),
        line,
        content_line: line,
        sections: sections.to_vec(),
        historical,
        language: None,
        virtual_path: None,
        reason: None,
        content: block_content,
    };
    let snippets: Vec<&str> = inline_code_snippets(content)
        .into_iter()
        .filter(|snippet| LOOKS_ACTIONABLE_PATTERN.is_match(snippet))
        .collect();
    if !snippets.is_empty() {
        return snippets
            .into_iter()
            .map(|snippet| base("inline", snippet.to_owned()))
            .collect();
    }
    if LOOKS_ACTIONABLE_PATTERN.is_match(content) {
        return vec![base("shell", content.to_owned())];
    }
    if PROSE_PATTERN.is_match(content) {
        return vec![base("prose", String::new())];
    }
    Vec::new()
}

struct DocumentReader {
    fence: Option<Fence>,
    sections: Vec<(usize, String)>,
    previous: String,
    comment: bool,
}

impl DocumentReader {
    fn new() -> Self {
        Self {
            fence: None,
            sections: Vec::new(),
            previous: String::new(),
            comment: false,
        }
    }

    fn read(&mut self, line: &str, number: i64) -> Vec<AnswerBlock> {
        if self.fence.is_some() {
            let closes = closes_fence(line, &self.fence.as_ref().expect("fence").marker);
            if !closes {
                self.fence
                    .as_mut()
                    .expect("fence")
                    .content
                    .push(line.to_owned());
                return Vec::new();
            }
            let fence = self.fence.take().expect("fence");
            let result = fenced_block(&fence, true);
            self.previous.clear();
            return vec![result];
        }
        if self.hidden(line) {
            return Vec::new();
        }
        if let Some(captures) = HEADING_PATTERN.captures(line) {
            let hashes = captures.get(1).map(|value| value.as_str()).unwrap_or("");
            let text = captures.get(2).map(|value| value.as_str()).unwrap_or("");
            if !hashes.is_empty() && !text.is_empty() {
                let level = hashes.len();
                self.sections.retain(|(existing, _)| *existing < level);
                self.sections.push((level, slice_utf16(text, 160)));
                self.previous.clear();
                return Vec::new();
            }
        }
        let sections: Vec<String> = self
            .sections
            .iter()
            .map(|(_, section)| section.clone())
            .collect();
        let context_historical = sections
            .iter()
            .any(|section| NEGATIVE_PATTERN.is_match(section))
            || NEGATIVE_PATTERN.is_match(&self.previous);
        self.fence = starts_fence(line, number, &sections, context_historical);
        if self.fence.is_some() {
            return Vec::new();
        }
        // Blank lines preserve the qualifier immediately before an example.
        if !js_trim(line).is_empty() {
            self.previous = slice_utf16(line, 300);
        }
        inline_blocks(
            line,
            number,
            &sections,
            context_historical || NEGATIVE_PATTERN.is_match(line),
        )
    }

    fn hidden(&mut self, line: &str) -> bool {
        if self.comment {
            if line.contains("-->") {
                self.comment = false;
            }
            return true;
        }
        if js_trim_start(line).starts_with("<!--") {
            self.comment = !line.contains("-->");
            return true;
        }
        js_trim_start(line).starts_with('>')
    }

    fn finish(&mut self) -> Vec<AnswerBlock> {
        match self.fence.take() {
            Some(fence) => vec![fenced_block(&fence, false)],
            None => Vec::new(),
        }
    }
}

pub fn extract_answer(content: &str) -> AnswerExtraction {
    if content.len() > MAX_ANSWER_BYTES {
        return AnswerExtraction {
            blocks: Vec::new(),
            truncated: Some("byte-limit".to_owned()),
        };
    }
    let mut reader = DocumentReader::new();
    let mut blocks: Vec<AnswerBlock> = Vec::new();
    let mut line_number = 0i64;
    for literal in split_lines(content) {
        line_number += 1;
        for mut block in reader.read(literal, line_number) {
            if blocks.len() == MAX_ANSWER_BLOCKS {
                return AnswerExtraction {
                    blocks,
                    truncated: Some("block-limit".to_owned()),
                };
            }
            block.number = blocks.len() + 1;
            blocks.push(block);
        }
    }
    for mut block in reader.finish() {
        if blocks.len() == MAX_ANSWER_BLOCKS {
            return AnswerExtraction {
                blocks,
                truncated: Some("block-limit".to_owned()),
            };
        }
        block.number = blocks.len() + 1;
        blocks.push(block);
    }
    AnswerExtraction {
        blocks,
        truncated: None,
    }
}
