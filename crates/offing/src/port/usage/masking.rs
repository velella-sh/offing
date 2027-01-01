//! Port of `src/usage/masking.ts`.
//!
//! JavaScript string indices are UTF-16 code units. The scanner keeps the same indices, while the
//! output slots follow `[...line]` (one slot per Unicode code point). Keeping both exactly reproduces
//! the baseline even for astral characters; the only unavoidable difference is that a lone surrogate
//! cannot be stored in a Rust `String` and is replaced with U+FFFD when a delimiter is sliced out.

use serde::{Deserialize, Serialize};

use crate::port::usage::support::{trim, utf16_len};
use crate::types::SourceLanguage;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RubyPercentState {
    pub delimiter: String,
    pub closer: String,
    pub paired: bool,
    pub depth: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RubyQuoteState {
    pub quote: String,
    pub escaped: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RubyOpenString {
    Percent(RubyPercentState),
    Quote(RubyQuoteState),
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaskState {
    #[serde(default)]
    pub block_comment: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swift_block_comment_depth: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby_block: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heredoc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_end: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_string: Option<RubyOpenString>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swift_multiline_string: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csharp_verbatim: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaskOutcome {
    Continue,
    Stop,
    Finish,
}

struct MaskCursor<'a> {
    units: &'a [u16],
    output: Vec<Option<String>>,
    index: usize,
    quote: Option<String>,
    escaped: bool,
    percent: Option<RubyPercentState>,
}

fn units_of(line: &str) -> Vec<u16> {
    line.encode_utf16().collect()
}

fn unit_string(unit: u16) -> String {
    String::from_utf16_lossy(&[unit])
}

fn char_at_units(units: &[u16], index: usize) -> Option<char> {
    let unit = *units.get(index)?;
    if (0xd800..=0xdbff).contains(&unit)
        && let Some(low) = units.get(index + 1)
        && (0xdc00..=0xdfff).contains(low)
    {
        return char::decode_utf16([unit, *low]).next().and_then(Result::ok);
    }
    char::from_u32(unit as u32)
}

fn is_js_whitespace(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

fn is_word_unit(unit: u16) -> bool {
    let byte = unit as u32;
    byte < 128 && ((byte as u8).is_ascii_alphanumeric() || byte == b'_' as u32)
}

fn is_marker_unit(unit: u16) -> bool {
    matches!(
        unit,
        0x71 | 0x51 | 0x77 | 0x57 | 0x72 | 0x73 | 0x78 | 0x69 | 0x49
    )
}

fn delimiter_can_be_plain(unit: u16) -> bool {
    if is_word_unit(unit) {
        return false;
    }
    match char_at_units(&[unit], 0) {
        Some(character) => !is_js_whitespace(character),
        None => true,
    }
}

fn closes_comment_keyword(line: &str, keyword: &str) -> bool {
    let Some(rest) = line.strip_prefix(keyword) else {
        return false;
    };
    match rest.chars().next() {
        None => true,
        Some(character) => !(character.is_ascii_alphanumeric() || character == '_'),
    }
}

fn ruby_percent_open_units(units: &[u16], index: usize) -> Option<RubyPercentState> {
    if units.get(index) != Some(&(b'%' as u16)) {
        return None;
    }
    let mut cursor = index + 1;
    if let Some(marker) = units.get(cursor)
        && is_marker_unit(*marker)
    {
        cursor += 1;
    }
    let delimiter = *units.get(cursor)?;
    let closer = match delimiter {
        unit if unit == b'(' as u16 => b')' as u16,
        unit if unit == b'[' as u16 => b']' as u16,
        unit if unit == b'{' as u16 => b'}' as u16,
        unit if unit == b'<' as u16 => b'>' as u16,
        unit if delimiter_can_be_plain(unit) => unit,
        _ => return None,
    };
    Some(RubyPercentState {
        delimiter: unit_string(delimiter),
        closer: unit_string(closer),
        paired: closer != delimiter,
        depth: 1,
    })
}

fn first_unit(text: &str) -> Option<u16> {
    text.encode_utf16().next()
}

fn ruby_percent_close_units(
    units: &[u16],
    from: usize,
    state: &mut RubyPercentState,
) -> Option<usize> {
    let delimiter = first_unit(&state.delimiter);
    let closer = first_unit(&state.closer);
    let mut position = from;
    while position < units.len() {
        let character = Some(units[position]);
        if character == Some(b'\\' as u16) && position + 1 < units.len() {
            position += 2;
            continue;
        }
        if state.paired && character == delimiter {
            state.depth += 1;
        } else if character == closer {
            state.depth = state.depth.saturating_sub(1);
            if state.depth == 0 {
                return Some(position);
            }
        }
        position += 1;
    }
    None
}

fn ruby_regex_may_start_units(units: &[u16], index: usize) -> bool {
    let mut prev = index as isize - 1;
    while prev >= 0 && matches!(units[prev as usize], u if u == b' ' as u16 || u == b'\t' as u16) {
        prev -= 1;
    }
    if prev < 0 {
        return true;
    }
    let unit = units[prev as usize];
    !(is_word_unit(unit) || unit == b'$' as u16 || unit == b')' as u16 || unit == b']' as u16)
}

fn ruby_regex_end_units(units: &[u16], start: usize) -> Option<usize> {
    let mut escaped = false;
    let mut index = start + 1;
    while index < units.len() {
        let character = units[index];
        if escaped {
            escaped = false;
            index += 1;
            continue;
        }
        if character == b'\\' as u16 {
            escaped = true;
            index += 1;
            continue;
        }
        if character == b'/' as u16 {
            let mut end = index;
            while end + 1 < units.len() {
                let next = units[end + 1] as u32;
                if next < 128 && (next as u8).is_ascii_lowercase() {
                    end += 1;
                } else {
                    break;
                }
            }
            return Some(end);
        }
        index += 1;
    }
    None
}

fn csharp_verbatim_end_units(units: &[u16], from: usize) -> Option<usize> {
    let mut index = from;
    while index < units.len() {
        if units[index] != b'"' as u16 {
            index += 1;
            continue;
        }
        if units.get(index + 1) == Some(&(b'"' as u16)) {
            index += 2;
            continue;
        }
        return Some(index);
    }
    None
}

/// Open a Ruby percent literal at `index` (UTF-16), or `None` when the text is not one.
pub fn ruby_percent_open(line: &str, index: usize) -> Option<RubyPercentState> {
    ruby_percent_open_units(&units_of(line), index)
}

/// Advance through a percent literal body starting at `from` (UTF-16).
pub fn ruby_percent_close(line: &str, from: usize, state: &mut RubyPercentState) -> Option<usize> {
    ruby_percent_close_units(&units_of(line), from, state)
}

/// True when `/` at `index` (UTF-16) can start a regexp rather than division.
pub fn ruby_regex_may_start(line: &str, index: usize) -> bool {
    ruby_regex_may_start_units(&units_of(line), index)
}

/// End index of a `/.../` regexp starting at `start` (UTF-16), including trailing flags.
pub fn ruby_regex_end(line: &str, start: usize) -> Option<usize> {
    ruby_regex_end_units(&units_of(line), start)
}

/// Index of the quote that closes a C# verbatim string whose body starts at `from` (UTF-16).
pub fn csharp_verbatim_end(line: &str, from: usize) -> Option<usize> {
    csharp_verbatim_end_units(&units_of(line), from)
}

fn character_at(cursor: &MaskCursor) -> String {
    cursor
        .output
        .get(cursor.index)
        .and_then(Clone::clone)
        .unwrap_or_default()
}

fn next_at(cursor: &MaskCursor) -> Option<String> {
    cursor.output.get(cursor.index + 1).and_then(Clone::clone)
}

fn set_output(cursor: &mut MaskCursor, index: usize, value: &str) {
    if index >= cursor.output.len() {
        cursor.output.resize(index + 1, None);
    }
    cursor.output[index] = Some(value.to_owned());
}

fn blank_range(cursor: &mut MaskCursor, from: usize, to: isize) {
    let mut index = from as isize;
    while index <= to {
        if index >= 0 {
            set_output(cursor, index as usize, " ");
        }
        index += 1;
    }
}

fn blank_rest(cursor: &mut MaskCursor) {
    let to = cursor.output.len() as isize - 1;
    blank_range(cursor, cursor.index, to);
}

fn masked_text(cursor: &MaskCursor) -> String {
    let mut text = String::new();
    for value in cursor.output.iter().flatten() {
        text.push_str(value);
    }
    text
}

fn parse_php_heredoc_label(units: &[u16]) -> Option<String> {
    if units.len() < 3
        || units[0] != b'<' as u16
        || units[1] != b'<' as u16
        || units[2] != b'<' as u16
    {
        return None;
    }
    let mut cursor = 3;
    let quote = units
        .get(cursor)
        .copied()
        .filter(|unit| *unit == b'\'' as u16 || *unit == b'"' as u16);
    if quote.is_some() {
        cursor += 1;
    }
    let first = *units.get(cursor)?;
    if !(is_word_unit(first) && !(first as u8).is_ascii_digit()) {
        return None;
    }
    let start = cursor;
    cursor += 1;
    while cursor < units.len() && is_word_unit(units[cursor]) {
        cursor += 1;
    }
    if let Some(quote) = quote {
        if units.get(cursor) != Some(&quote) {
            return None;
        }
        return Some(String::from_utf16_lossy(&units[start..cursor]));
    }
    Some(String::from_utf16_lossy(&units[start..cursor]))
}

fn parse_ruby_heredoc(units: &[u16]) -> Option<(String, usize)> {
    if units.len() < 2 || units[0] != b'<' as u16 || units[1] != b'<' as u16 {
        return None;
    }
    let mut cursor = 2;
    if let Some(unit) = units.get(cursor)
        && (*unit == b'-' as u16 || *unit == b'~' as u16)
    {
        cursor += 1;
    }
    let first = *units.get(cursor)?;
    if first == b'\'' as u16 || first == b'"' as u16 {
        let quote = first;
        let start = cursor + 1;
        let mut end = start;
        while end < units.len() && units[end] != quote {
            if units[end] == b'\n' as u16 {
                return None;
            }
            end += 1;
        }
        if end >= units.len() || end == start {
            return None;
        }
        return Some((String::from_utf16_lossy(&units[start..end]), end + 1));
    }
    if !(is_word_unit(first) && !(first as u8).is_ascii_digit()) {
        return None;
    }
    let start = cursor;
    cursor += 1;
    while cursor < units.len() && is_word_unit(units[cursor]) {
        cursor += 1;
    }
    Some((String::from_utf16_lossy(&units[start..cursor]), cursor))
}

fn mask_block_comment(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if !state.block_comment {
        return None;
    }
    let character = character_at(cursor);
    set_output(cursor, cursor.index, " ");
    if *language == SourceLanguage::Swift
        && character == "/"
        && next_at(cursor).as_deref() == Some("*")
    {
        set_output(cursor, cursor.index + 1, " ");
        state.swift_block_comment_depth = Some(state.swift_block_comment_depth.unwrap_or(1) + 1);
        cursor.index += 1;
        return Some(MaskOutcome::Continue);
    }
    if character == "*" && next_at(cursor).as_deref() == Some("/") {
        close_block_comment(cursor, language, state);
    }
    Some(MaskOutcome::Continue)
}

fn close_block_comment(cursor: &mut MaskCursor, language: &SourceLanguage, state: &mut MaskState) {
    set_output(cursor, cursor.index + 1, " ");
    let depth = state.swift_block_comment_depth.unwrap_or(1);
    if *language == SourceLanguage::Swift && depth > 1 {
        state.swift_block_comment_depth = Some(depth - 1);
    } else {
        state.block_comment = false;
        state.swift_block_comment_depth = None;
    }
    cursor.index += 1;
}

fn mask_open_quote(cursor: &mut MaskCursor) -> Option<MaskOutcome> {
    let quote = cursor.quote.clone()?;
    let character = character_at(cursor);
    set_output(cursor, cursor.index, " ");
    if !cursor.escaped && character == quote {
        cursor.quote = None;
    }
    cursor.escaped = character == "\\" && !cursor.escaped;
    Some(MaskOutcome::Continue)
}

fn mask_swift_multiline(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Swift {
        return None;
    }
    let start = cursor.index;
    if start + 3 > cursor.units.len()
        || cursor.units[start] != b'"' as u16
        || cursor.units[start + 1] != b'"' as u16
        || cursor.units[start + 2] != b'"' as u16
    {
        return None;
    }
    let from = cursor.index + 3;
    let mut end = None;
    let mut position = from;
    while position + 3 <= cursor.units.len() {
        if cursor.units[position] == b'"' as u16
            && cursor.units[position + 1] == b'"' as u16
            && cursor.units[position + 2] == b'"' as u16
        {
            end = Some(position);
            break;
        }
        position += 1;
    }
    let Some(end) = end else {
        blank_rest(cursor);
        state.swift_multiline_string = Some(true);
        return Some(MaskOutcome::Finish);
    };
    blank_range(cursor, cursor.index, (end + 2) as isize);
    cursor.index = end + 2;
    Some(MaskOutcome::Continue)
}

fn mask_ruby_character(cursor: &mut MaskCursor, language: &SourceLanguage) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Ruby || character_at(cursor) != "?" {
        return None;
    }
    let next = next_at(cursor)?;
    if next == " " || next == "\t" {
        return None;
    }
    let through = if next == "\\" && cursor.index + 2 < cursor.output.len() {
        cursor.index + 2
    } else {
        cursor.index + 1
    };
    blank_range(cursor, cursor.index, through as isize);
    cursor.index = through;
    Some(MaskOutcome::Continue)
}

fn mask_ruby_regexp(cursor: &mut MaskCursor, language: &SourceLanguage) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Ruby || character_at(cursor) != "/" {
        return None;
    }
    if next_at(cursor).as_deref() == Some("=")
        || !ruby_regex_may_start_units(cursor.units, cursor.index)
    {
        return None;
    }
    match ruby_regex_end_units(cursor.units, cursor.index) {
        None => {
            blank_rest(cursor);
            Some(MaskOutcome::Stop)
        }
        Some(end) => {
            blank_range(cursor, cursor.index, end as isize);
            cursor.index = end;
            Some(MaskOutcome::Continue)
        }
    }
}

fn mask_ruby_percent(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Ruby || character_at(cursor) != "%" {
        return None;
    }
    let mut opened = ruby_percent_open_units(cursor.units, cursor.index)?;
    let has_marker = cursor
        .units
        .get(cursor.index + 1)
        .is_some_and(|unit| is_marker_unit(*unit));
    let body_start = if has_marker {
        cursor.index + 3
    } else {
        cursor.index + 2
    };
    let closed = ruby_percent_close_units(cursor.units, body_start, &mut opened);
    let through = match closed {
        Some(closed) => closed as isize,
        None => cursor.units.len() as isize - 1,
    };
    blank_range(cursor, cursor.index, through);
    match closed {
        None => {
            state.open_string = Some(RubyOpenString::Percent(opened));
            Some(MaskOutcome::Finish)
        }
        Some(_) => {
            cursor.index = through as usize;
            Some(MaskOutcome::Continue)
        }
    }
}

fn mask_php_heredoc(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Php {
        return None;
    }
    if character_at(cursor) != "<"
        || next_at(cursor).as_deref() != Some("<")
        || cursor.units.get(cursor.index + 2) != Some(&(b'<' as u16))
    {
        return None;
    }
    let slice = cursor.units.get(cursor.index..)?;
    let terminator = parse_php_heredoc_label(slice)?;
    state.heredoc = Some(terminator);
    blank_rest(cursor);
    Some(MaskOutcome::Finish)
}

fn mask_ruby_heredoc(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Ruby
        || character_at(cursor) != "<"
        || next_at(cursor).as_deref() != Some("<")
    {
        return None;
    }
    if cursor.index > 0 {
        let previous = cursor.units.get(cursor.index - 1).copied();
        if previous
            .is_some_and(|unit| is_word_unit(unit) || unit == b')' as u16 || unit == b']' as u16)
        {
            return None;
        }
    }
    let slice = cursor.units.get(cursor.index..)?;
    let (terminator, match_length) = parse_ruby_heredoc(slice)?;
    state.heredoc = Some(terminator);
    let through = cursor.index + match_length - 1;
    blank_range(cursor, cursor.index, through as isize);
    cursor.index = through;
    Some(MaskOutcome::Continue)
}

fn mask_csharp_verbatim(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if *language != SourceLanguage::Csharp
        || character_at(cursor) != "@"
        || next_at(cursor).as_deref() != Some("\"")
    {
        return None;
    }
    match csharp_verbatim_end_units(cursor.units, cursor.index + 2) {
        None => {
            blank_rest(cursor);
            state.csharp_verbatim = Some(true);
            Some(MaskOutcome::Finish)
        }
        Some(end) => {
            blank_range(cursor, cursor.index, end as isize);
            cursor.index = end;
            Some(MaskOutcome::Continue)
        }
    }
}

fn mask_quote_open(cursor: &mut MaskCursor, language: &SourceLanguage) -> Option<MaskOutcome> {
    let character = character_at(cursor);
    let opens = character == "\""
        || (character == "'" && *language != SourceLanguage::Rust)
        || (character == "`"
            && *language != SourceLanguage::Python
            && *language != SourceLanguage::Rust);
    if !opens {
        return None;
    }
    cursor.quote = Some(character);
    set_output(cursor, cursor.index, " ");
    cursor.escaped = false;
    Some(MaskOutcome::Continue)
}

fn mask_block_comment_open(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if *language == SourceLanguage::Python || *language == SourceLanguage::Ruby {
        return None;
    }
    if character_at(cursor) != "/" || next_at(cursor).as_deref() != Some("*") {
        return None;
    }
    blank_range(cursor, cursor.index, (cursor.index + 1) as isize);
    state.block_comment = true;
    if *language == SourceLanguage::Swift {
        state.swift_block_comment_depth = Some(1);
    }
    cursor.index += 1;
    Some(MaskOutcome::Continue)
}

fn is_line_comment_start(cursor: &MaskCursor, language: &SourceLanguage) -> bool {
    let character = character_at(cursor);
    if character == "#" {
        return *language == SourceLanguage::Python
            || *language == SourceLanguage::Ruby
            || (*language == SourceLanguage::Php && next_at(cursor).as_deref() != Some("["));
    }
    if character == "/" && next_at(cursor).as_deref() == Some("/") {
        return *language != SourceLanguage::Python && *language != SourceLanguage::Ruby;
    }
    false
}

fn mask_line_comment(cursor: &mut MaskCursor, language: &SourceLanguage) -> Option<MaskOutcome> {
    if !is_line_comment_start(cursor, language) {
        return None;
    }
    blank_rest(cursor);
    Some(MaskOutcome::Stop)
}

fn mask_one_step(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskOutcome> {
    if let Some(outcome) = mask_block_comment(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_open_quote(cursor) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_swift_multiline(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_ruby_character(cursor, language) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_ruby_regexp(cursor, language) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_ruby_percent(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_php_heredoc(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_ruby_heredoc(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_csharp_verbatim(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_quote_open(cursor, language) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_block_comment_open(cursor, language, state) {
        return Some(outcome);
    }
    if let Some(outcome) = mask_line_comment(cursor, language) {
        return Some(outcome);
    }
    None
}

fn scan_masked_line(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> MaskOutcome {
    loop {
        if cursor.index >= cursor.output.len() {
            return MaskOutcome::Stop;
        }
        if let Some(outcome) = mask_one_step(cursor, language, state)
            && outcome != MaskOutcome::Continue
        {
            return outcome;
        }
        cursor.index += 1;
    }
}

fn mask_ruby_whole_line(line: &str, state: &mut MaskState) -> Option<String> {
    let blanked = " ".repeat(utf16_len(line));
    if state.after_end == Some(true) {
        return Some(blanked);
    }
    if line == "__END__" {
        state.after_end = Some(true);
        return Some(blanked);
    }
    if let Some(heredoc) = state.heredoc.clone() {
        if trim(line) == heredoc {
            state.heredoc = None;
        }
        return Some(blanked);
    }
    if state.ruby_block == Some(true) {
        if closes_comment_keyword(line, "=end") {
            state.ruby_block = Some(false);
        }
        return Some(blanked);
    }
    if closes_comment_keyword(line, "=begin") {
        state.ruby_block = Some(true);
        return Some(blanked);
    }
    None
}

fn mask_php_whole_line(line: &str, state: &mut MaskState) -> Option<String> {
    let heredoc = state.heredoc.clone()?;
    let trimmed = trim(line);
    if trimmed == heredoc || trimmed == format!("{heredoc};") {
        state.heredoc = None;
    }
    Some(" ".repeat(utf16_len(line)))
}

fn mask_whole_line(line: &str, language: &SourceLanguage, state: &mut MaskState) -> Option<String> {
    if *language == SourceLanguage::Ruby {
        return mask_ruby_whole_line(line, state);
    }
    if *language == SourceLanguage::Php {
        return mask_php_whole_line(line, state);
    }
    None
}

fn ruby_mask_trigger(units: &[u16]) -> bool {
    units.iter().any(|unit| {
        matches!(
            *unit as u32,
            value if value < 128
                && matches!(
                    value as u8,
                    b'#' | b'"' | b'\'' | b'%' | b'`' | b'<' | b'/' | b'?'
                )
        )
    })
}

fn open_mask_cursor<'a>(
    line: &str,
    units: &'a [u16],
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<MaskCursor<'a>> {
    if *language == SourceLanguage::Ruby
        && !state.block_comment
        && state.open_string.is_none()
        && !ruby_mask_trigger(units)
    {
        return None;
    }
    let open = state.open_string.take();
    let (quote, escaped, percent) = match open {
        Some(RubyOpenString::Quote(RubyQuoteState { quote, escaped })) => {
            (Some(quote), escaped, None)
        }
        Some(RubyOpenString::Percent(state)) => (None, false, Some(state)),
        None => (None, false, None),
    };
    Some(MaskCursor {
        units,
        output: line
            .chars()
            .map(|character| Some(character.to_string()))
            .collect(),
        index: 0,
        quote,
        escaped,
        percent,
    })
}

fn resume_carried_literal(
    cursor: &mut MaskCursor,
    language: &SourceLanguage,
    state: &mut MaskState,
) -> Option<String> {
    if *language == SourceLanguage::Swift && state.swift_multiline_string == Some(true) {
        let end = find_triple_quote(cursor.units, 0);
        let Some(end) = end else {
            return Some(" ".repeat(cursor.units.len()));
        };
        blank_range(cursor, 0, (end + 2) as isize);
        state.swift_multiline_string = Some(false);
        cursor.index = end + 3;
    }
    if *language == SourceLanguage::Csharp && state.csharp_verbatim == Some(true) {
        let Some(end) = csharp_verbatim_end_units(cursor.units, 0) else {
            return Some(" ".repeat(cursor.units.len()));
        };
        blank_range(cursor, 0, end as isize);
        state.csharp_verbatim = Some(false);
        cursor.index = end + 1;
    }
    let percent = cursor.percent.take()?;
    let mut percent = percent;
    let closed = ruby_percent_close_units(cursor.units, 0, &mut percent);
    let through = match closed {
        Some(closed) => closed as isize,
        None => cursor.units.len() as isize - 1,
    };
    blank_range(cursor, 0, through);
    match closed {
        None => {
            state.open_string = Some(RubyOpenString::Percent(percent));
            Some(masked_text(cursor))
        }
        Some(closed) => {
            cursor.index = closed + 1;
            None
        }
    }
}

fn find_triple_quote(units: &[u16], from: usize) -> Option<usize> {
    let mut index = from;
    while index + 3 <= units.len() {
        if units[index] == b'"' as u16
            && units[index + 1] == b'"' as u16
            && units[index + 2] == b'"' as u16
        {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn commit_carried_quote(cursor: &MaskCursor, language: &SourceLanguage, state: &mut MaskState) {
    if (*language != SourceLanguage::Ruby && *language != SourceLanguage::Php)
        || cursor.quote.is_none()
    {
        return;
    }
    state.open_string = Some(RubyOpenString::Quote(RubyQuoteState {
        quote: cursor.quote.clone().unwrap_or_default(),
        escaped: cursor.escaped,
    }));
}

/// Blanks the strings, comments, and literals of one source line so a keyword search cannot match inside them.
pub fn mask_code_line(line: &str, language: &SourceLanguage, state: &mut MaskState) -> String {
    if let Some(whole) = mask_whole_line(line, language, state) {
        return whole;
    }
    let units = units_of(line);
    let mut cursor = match open_mask_cursor(line, &units, language, state) {
        Some(cursor) => cursor,
        None => return line.to_owned(),
    };
    if let Some(carried) = resume_carried_literal(&mut cursor, language, state) {
        return carried;
    }
    if scan_masked_line(&mut cursor, language, state) == MaskOutcome::Stop {
        commit_carried_quote(&cursor, language, state);
    }
    masked_text(&cursor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn masked(line: &str, language: SourceLanguage) -> String {
        mask_code_line(line, &language, &mut MaskState::default())
    }

    #[test]
    fn masks_comments_and_strings_keeping_length() {
        assert_eq!(
            masked("const x = \"a b\"; // keep", SourceLanguage::Javascript),
            "const x =      ;        "
        );
        assert_eq!(
            masked("print('#é') # comment", SourceLanguage::Python),
            "print(    )          "
        );
        // The baseline mixes code-point output slots with UTF-16 line indices for astral chars.
        assert_eq!(
            masked("let s = \"😀héllo\"; // ok", SourceLanguage::Javascript),
            "let s =         ;      "
        );
    }

    #[test]
    fn keeps_non_ascii_columns_in_place() {
        let out = masked("const é = 'x';", SourceLanguage::Javascript);
        assert_eq!(out, "const é =    ;");
    }

    #[test]
    fn carries_ruby_and_php_literals_across_lines() {
        let mut state = MaskState::default();
        assert_eq!(
            mask_code_line("require 'foo", &SourceLanguage::Ruby, &mut state),
            "require     "
        );
        assert_eq!(
            mask_code_line("bar' # done", &SourceLanguage::Ruby, &mut state),
            "           "
        );
        let mut state = MaskState::default();
        assert_eq!(
            mask_code_line("echo <<<EOF", &SourceLanguage::Php, &mut state),
            "echo       "
        );
        assert_eq!(
            mask_code_line("hello", &SourceLanguage::Php, &mut state),
            "     "
        );
        assert_eq!(
            mask_code_line("EOF;", &SourceLanguage::Php, &mut state),
            "    "
        );
        assert!(state.heredoc.is_none());
    }

    #[test]
    fn matches_baseline_multiline_mask_states() {
        let mut swift = MaskState::default();
        assert_eq!(
            mask_code_line("let s = \"\"\"hello", &SourceLanguage::Swift, &mut swift),
            "let s =         "
        );
        assert_eq!(swift.swift_multiline_string, Some(true));
        assert_eq!(
            mask_code_line("world\"\"\" + x", &SourceLanguage::Swift, &mut swift),
            "         + x"
        );
        assert_eq!(
            mask_code_line("/* a /* b */ c */ d", &SourceLanguage::Swift, &mut swift),
            "                  d"
        );

        let mut csharp = MaskState::default();
        assert_eq!(
            mask_code_line("var s = @\"a\"\"b", &SourceLanguage::Csharp, &mut csharp),
            "var s =       "
        );
        assert_eq!(csharp.csharp_verbatim, Some(true));
        assert_eq!(
            mask_code_line("\" + x;", &SourceLanguage::Csharp, &mut csharp),
            "  + x;"
        );

        let mut ruby = MaskState::default();
        assert_eq!(
            mask_code_line("s = %q{hello", &SourceLanguage::Ruby, &mut ruby),
            "s =         "
        );
        assert_eq!(
            ruby.open_string,
            Some(RubyOpenString::Percent(RubyPercentState {
                delimiter: "{".to_owned(),
                closer: "}".to_owned(),
                paired: true,
                depth: 1,
            }))
        );
        assert_eq!(
            mask_code_line("world} + z", &SourceLanguage::Ruby, &mut ruby),
            "       + z"
        );
        assert_eq!(
            mask_code_line("r = /a\\/b/gi + 1", &SourceLanguage::Ruby, &mut ruby),
            "r =          + 1"
        );
        assert_eq!(
            mask_code_line("c = ?a + 1", &SourceLanguage::Ruby, &mut ruby),
            "c =    + 1"
        );

        let mut php = MaskState::default();
        assert_eq!(
            mask_code_line("$a = <<<'EOT'", &SourceLanguage::Php, &mut php),
            "$a =         "
        );
        assert_eq!(php.heredoc.as_deref(), Some("EOT"));
        assert_eq!(
            mask_code_line("EOT;", &SourceLanguage::Php, &mut php),
            "    "
        );
        assert!(php.heredoc.is_none());
        assert_eq!(
            mask_code_line("#[Attr] class X {} # c", &SourceLanguage::Php, &mut php),
            "#[Attr] class X {}    "
        );
    }

    #[test]
    fn handles_ruby_data_blocks_and_heredocs() {
        let mut state = MaskState::default();
        assert_eq!(
            mask_code_line("=begin", &SourceLanguage::Ruby, &mut state),
            "      "
        );
        assert_eq!(
            mask_code_line("x = 1", &SourceLanguage::Ruby, &mut state),
            "     "
        );
        assert_eq!(
            mask_code_line("=end", &SourceLanguage::Ruby, &mut state),
            "    "
        );
        assert_eq!(
            mask_code_line("x = 2", &SourceLanguage::Ruby, &mut state),
            "x = 2"
        );
        assert_eq!(
            mask_code_line("__END__", &SourceLanguage::Ruby, &mut state),
            "       "
        );
        assert_eq!(
            mask_code_line("anything", &SourceLanguage::Ruby, &mut state),
            "        "
        );
    }
}
