//! Port of `src/detectors/android/gradle-scan.ts`.

use regex::Regex;
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub const MAXIMUM_DECLARATIONS: usize = 5000;

static LITERAL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+(?:\.[0-9]+)*(?:[-.][0-9A-Za-z.]+)?$").expect("literal version")
});

pub(super) fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000D}'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

pub(super) fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn from_units(value: &[u16]) -> String {
    String::from_utf16_lossy(value)
}

fn starts_units(source: &[u16], index: usize, needle: &[u16]) -> bool {
    index + needle.len() <= source.len() && source[index..index + needle.len()] == *needle
}

fn index_of_units(source: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if needle.is_empty() || from > source.len() {
        return None;
    }
    if needle.len() > source.len() - from {
        return None;
    }
    (from..=source.len() - needle.len())
        .find(|&index| source[index..index + needle.len()] == *needle)
}

fn blank_units(source: &[u16]) -> Vec<u16> {
    source
        .iter()
        .map(|unit| if *unit == 0x0a { 0x0a } else { 0x20 })
        .collect()
}

pub fn is_literal_version(value: &str) -> bool {
    LITERAL_VERSION.is_match(value)
}

pub fn blank_non_newlines(text: &str) -> String {
    from_units(&blank_units(&units(text)))
}

fn starts_masked_span(source: &[u16], index: usize) -> bool {
    if starts_units(source, index, &[0x2f, 0x2f]) || starts_units(source, index, &[0x2f, 0x2a]) {
        return true;
    }
    let code = source[index];
    code == 0x22 || code == 0x27
}

fn mask_delimited(
    source: &[u16],
    index: usize,
    close: &[u16],
    open_length: usize,
) -> Option<(Vec<u16>, usize)> {
    let end = index_of_units(source, close, index + open_length)?;
    let next = end + close.len();
    Some((blank_units(&source[index..next]), next))
}

fn mask_quoted(source: &[u16], index: usize) -> Option<(Vec<u16>, usize)> {
    let quote_code = source[index];
    let mut position = index + 1;
    while position < source.len() {
        let code = source[position];
        if code == 0x0a {
            return None;
        }
        if code == 0x5c {
            position += 2;
            continue;
        }
        if code == quote_code {
            return Some((blank_units(&source[index..position + 1]), position + 1));
        }
        position += 1;
    }
    None
}

fn mask_span(source: &[u16], index: usize) -> Option<(Vec<u16>, usize)> {
    if starts_units(source, index, &[0x2f, 0x2f]) {
        let end = source[index..]
            .iter()
            .position(|unit| *unit == 0x0a)
            .map(|offset| index + offset);
        let stop = end.unwrap_or(source.len());
        return Some((blank_units(&source[index..stop]), stop));
    }
    if starts_units(source, index, &[0x2f, 0x2a]) {
        return mask_delimited(source, index, &[0x2a, 0x2f], 2);
    }
    if starts_units(source, index, &[0x22, 0x22, 0x22])
        || starts_units(source, index, &[0x27, 0x27, 0x27])
    {
        let close = &source[index..index + 3];
        return mask_delimited(source, index, close, 3);
    }
    mask_quoted(source, index)
}

fn plain_end(source: &[u16], from: usize) -> usize {
    let mut index = from;
    while index < source.len() {
        let code = source[index];
        if code == 0x2f {
            let next = source.get(index + 1).copied().unwrap_or(0);
            if next == 0x2f || next == 0x2a {
                break;
            }
        } else if code == 0x22 || code == 0x27 {
            break;
        }
        index += 1;
    }
    index
}

pub fn mask_gradle_source(source: &str) -> Option<String> {
    let source = units(source);
    let mut chunks: Vec<u16> = Vec::with_capacity(source.len());
    let mut index = 0;
    while index < source.len() {
        if starts_masked_span(&source, index) {
            let (chunk, next) = mask_span(&source, index)?;
            chunks.extend(chunk);
            index = next;
            continue;
        }
        let end = plain_end(&source, index);
        chunks.extend_from_slice(&source[index..end]);
        index = end;
    }
    Some(from_units(&chunks))
}

pub(crate) fn mask_gradle_source_units(source: &[u16]) -> Option<Vec<u16>> {
    let mut chunks: Vec<u16> = Vec::with_capacity(source.len());
    let mut index = 0;
    while index < source.len() {
        if starts_masked_span(source, index) {
            let (chunk, next) = mask_span(source, index)?;
            chunks.extend(chunk);
            index = next;
            continue;
        }
        let end = plain_end(source, index);
        chunks.extend_from_slice(&source[index..end]);
        index = end;
    }
    Some(chunks)
}

pub fn blank_overlong_lines(text: &str) -> String {
    from_units(&blank_overlong_lines_units(&units(text)))
}

pub(crate) fn blank_overlong_lines_units(text: &[u16]) -> Vec<u16> {
    let mut joined = Vec::with_capacity(text.len());
    let mut start = 0;
    for index in 0..=text.len() {
        if index == text.len() || text[index] == 0x0a {
            let line = &text[start..index];
            if line.len() > MAXIMUM_LINE_LENGTH {
                joined.extend(std::iter::repeat_n(0x20, line.len()));
            } else {
                joined.extend_from_slice(line);
            }
            if index < text.len() {
                joined.push(0x0a);
            }
            start = index + 1;
        }
    }
    joined
}

#[derive(Clone, Debug)]
pub struct LineIndex {
    line_starts: Vec<usize>,
    length: usize,
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        Self::from_units(&units(text))
    }

    pub(crate) fn from_units(text: &[u16]) -> Self {
        let mut line_starts = vec![0];
        for (index, unit) in text.iter().enumerate() {
            if *unit == 0x0a {
                line_starts.push(index + 1);
            }
        }
        Self {
            line_starts,
            length: text.len(),
        }
    }

    pub fn line_at(&self, offset: usize) -> usize {
        let mut low = 0;
        let mut high = self.line_starts.len() - 1;
        while low < high {
            let mid = (low + high + 1) >> 1;
            if self.line_starts[mid] <= offset {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        low + 1
    }

    pub fn line_length_at(&self, offset: usize) -> usize {
        let line = self.line_at(offset) - 1;
        let start = self.line_starts[line];
        let end = match self.line_starts.get(line + 1) {
            Some(next) => next - 1,
            None => self.length,
        };
        end - start
    }
}

pub fn line_index(text: &str) -> LineIndex {
    LineIndex::new(text)
}
