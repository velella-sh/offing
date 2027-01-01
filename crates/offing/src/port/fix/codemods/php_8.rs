//! Port of `src/fix/codemods/php-8.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

use crate::port::collation::locale_compare;
use crate::port::detectors::special_support::js_space_pattern;
use crate::port::fix::codemods::shared::edits::{
    Edit, TrackedPatch, patch_for, slice_utf16, utf16_len, utf16_offset,
};
use crate::port::fix::codemods::shared::source::read_repository_file;
use crate::port::fix::codemods::shared::targets::refusal_at;
use crate::port::required::{CoreResult, js_trim};
use crate::port::source_files::source_files;
use crate::port::usage::checkout::checkout_source_ignored;
use crate::port::usage::masking::{MaskState, mask_code_line};
use crate::port::usage::support::is_js_whitespace;
use crate::types::{FilePatch, ScanResult, Severity, SourceLanguage, SourceLocation};
use serde_json::json;

pub const RULE_ID: &str = "php.language.php8-removal";
pub const RULE_TITLE: &str = "PHP 8 removed this syntax or function";

const RENAMES: [(&str, &str); 11] = [
    ("is_real", "is_float"),
    ("read_exif_data", "exif_read_data"),
    ("imap_header", "imap_headerinfo"),
    ("mbereg", "mb_ereg"),
    ("mberegi", "mb_eregi"),
    ("mbereg_replace", "mb_ereg_replace"),
    ("mberegi_replace", "mb_eregi_replace"),
    ("mbereg_match", "mb_ereg_match"),
    ("mbereg_search", "mb_ereg_search"),
    ("mbsplit", "mb_split"),
    ("mbregex_encoding", "mb_regex_encoding"),
];

const MANUAL: [(&str, &str); 13] = [
    (
        "create_function",
        "rewrite it as a closure; the code is a string",
    ),
    (
        "each",
        "the loop that replaces it depends on how the array pointer is used",
    ),
    (
        "money_format",
        "NumberFormatter needs a locale and a currency",
    ),
    (
        "convert_cyr_string",
        "name the source and target encodings for mb_convert_encoding",
    ),
    ("ezmlm_hash", "it has no replacement"),
    (
        "fgetss",
        "strip_tags on a line does not keep state across lines",
    ),
    (
        "gzgetss",
        "strip_tags on a line does not keep state across lines",
    ),
    ("image2wbmp", "imagewbmp takes different arguments"),
    ("jpeg2wbmp", "it has no replacement"),
    ("png2wbmp", "it has no replacement"),
    ("ldap_sort", "sort the entries after ldap_get_entries"),
    (
        "hebrevc",
        "it combined hebrev and nl2br; check where the result is printed",
    ),
    (
        "__autoload",
        "register the loader with spl_autoload_register",
    ),
];

const CONSTANT_NAMES: [&str; 3] = [
    "get_magic_quotes_gpc",
    "get_magic_quotes_runtime",
    "restore_include_path",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub start: usize,
    pub code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub path: String,
    pub text: String,
    pub regions: Vec<Region>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub offset: usize,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rewrite {
    pub edits: Vec<Edit>,
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallMatch {
    start: usize,
    end: usize,
    name: String,
}

#[derive(Clone, Copy, Debug)]
struct IndexedChar {
    utf16: usize,
    character: char,
}

fn indexed_chars(text: &str) -> Vec<IndexedChar> {
    let mut out = Vec::new();
    let mut utf16 = 0usize;
    for character in text.chars() {
        out.push(IndexedChar { utf16, character });
        utf16 += character.len_utf16();
    }
    out
}

fn is_ascii_word(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn is_js_space(character: char) -> bool {
    is_js_whitespace(character)
}

fn ascii_lower(character: char) -> char {
    character.to_ascii_lowercase()
}

fn starts_with_ignore_ascii_case(chars: &[IndexedChar], index: usize, needle: &str) -> bool {
    for (at, expected) in (index..).zip(needle.chars()) {
        let Some(entry) = chars.get(at) else {
            return false;
        };
        if ascii_lower(entry.character) != ascii_lower(expected) {
            return false;
        }
    }
    true
}

fn word_boundary_before(chars: &[IndexedChar], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    is_ascii_word(chars[index - 1].character) != is_ascii_word(chars[index].character)
}

fn preceded_by_keyword(
    chars: &[IndexedChar],
    index: usize,
    keyword: &str,
    amp: bool,
    backslash: bool,
) -> bool {
    let mut at = index;
    if backslash && at > 0 && chars[at - 1].character == '\\' {
        at -= 1;
    }
    if amp && at > 0 && chars[at - 1].character == '&' {
        at -= 1;
    }
    if at == 0 || !is_js_space(chars[at - 1].character) {
        return false;
    }
    while at > 0 && is_js_space(chars[at - 1].character) {
        at -= 1;
    }
    let length = keyword.chars().count();
    if at < length {
        return false;
    }
    let start = at - length;
    for (offset, expected) in keyword.chars().enumerate() {
        if ascii_lower(chars[start + offset].character) != ascii_lower(expected) {
            return false;
        }
    }
    start == 0 || !is_ascii_word(chars[start - 1].character)
}

fn call_excluded(chars: &[IndexedChar], index: usize) -> bool {
    if index > 0 {
        let previous = chars[index - 1].character;
        if is_ascii_word(previous) || matches!(previous, '$' | '>' | ':') {
            return true;
        }
        if previous == '\\' && index > 1 && is_ascii_word(chars[index - 2].character) {
            return true;
        }
    }
    preceded_by_keyword(chars, index, "function", true, false)
        || preceded_by_keyword(chars, index, "new", false, true)
}

fn whitespace_then_open_paren(chars: &[IndexedChar], mut at: usize) -> Option<usize> {
    while at < chars.len() && is_js_space(chars[at].character) {
        at += 1;
    }
    (chars.get(at).is_some_and(|entry| entry.character == '(')).then_some(at)
}

fn call_matches(text: &str, names: &[&str]) -> Vec<CallMatch> {
    let chars = indexed_chars(text);
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        let entry = chars[index];
        if word_boundary_before(&chars, index) && !call_excluded(&chars, index) {
            let mut matched = None;
            for name in names {
                if starts_with_ignore_ascii_case(&chars, index, name)
                    && whitespace_then_open_paren(&chars, index + name.chars().count()).is_some()
                {
                    matched = Some(*name);
                    break;
                }
            }
            if let Some(name) = matched {
                let end_index = index + name.chars().count();
                let end = chars
                    .get(end_index)
                    .map_or_else(|| utf16_len(text), |entry| entry.utf16);
                out.push(CallMatch {
                    start: entry.utf16,
                    end,
                    name: name.to_owned(),
                });
                index = end_index;
                continue;
            }
        }
        index += 1;
    }
    out
}

fn constant_calls_matches(text: &str) -> Vec<CallMatch> {
    let chars = indexed_chars(text);
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        if call_excluded(&chars, index) {
            index += 1;
            continue;
        }
        let mut name_index = index;
        if chars[index].character == '\\' {
            name_index += 1;
        }
        let Some(_) = chars.get(name_index) else {
            break;
        };
        if !word_boundary_before(&chars, name_index) {
            index += 1;
            continue;
        }
        let mut matched: Option<(&'static str, usize)> = None;
        for &name in &CONSTANT_NAMES {
            if starts_with_ignore_ascii_case(&chars, name_index, name) {
                let mut at = name_index + name.chars().count();
                if whitespace_then_open_paren(&chars, at).is_none() {
                    continue;
                }
                at = whitespace_then_open_paren(&chars, at).unwrap_or(at) + 1;
                while at < chars.len() && is_js_space(chars[at].character) {
                    at += 1;
                }
                if chars.get(at).is_some_and(|next| next.character == ')') {
                    matched = Some((name, at + 1));
                    break;
                }
            }
        }
        if let Some((name, end_index)) = matched {
            let end = chars
                .get(end_index)
                .map_or_else(|| utf16_len(text), |entry| entry.utf16);
            out.push(CallMatch {
                start: chars[index].utf16,
                end,
                name: name.to_owned(),
            });
            index = end_index;
            continue;
        }
        index += 1;
    }
    out
}

fn declaration_matches(text: &str) -> Vec<CallMatch> {
    let chars = indexed_chars(text);
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        if word_boundary_before(&chars, index)
            && starts_with_ignore_ascii_case(&chars, index, "function")
        {
            let mut at = index + "function".chars().count();
            if at < chars.len() && is_ascii_word(chars[at].character) {
                index += 1;
                continue;
            }
            let space_start = at;
            while at < chars.len() && is_js_space(chars[at].character) {
                at += 1;
            }
            if at > space_start && at < chars.len() && chars[at].character == '&' {
                at += 1;
            }
            if starts_with_ignore_ascii_case(&chars, at, "__autoload") {
                let name_end = at + "__autoload".chars().count();
                let mut paren = name_end;
                if paren < chars.len() && is_ascii_word(chars[paren].character) {
                    index += 1;
                    continue;
                }
                while paren < chars.len() && is_js_space(chars[paren].character) {
                    paren += 1;
                }
                if chars.get(paren).is_some_and(|entry| entry.character == '(') {
                    let end_index = paren + 1;
                    let end = chars
                        .get(end_index)
                        .map_or_else(|| utf16_len(text), |entry| entry.utf16);
                    out.push(CallMatch {
                        start: chars[index].utf16,
                        end,
                        name: "__autoload".to_owned(),
                    });
                    index = end_index;
                    continue;
                }
            }
        }
        index += 1;
    }
    out
}

/// The PHP code blocks in `text`, with comments and strings masked line by line.
pub fn php_regions(text: &str) -> Vec<Region> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut regions = Vec::new();
    let mut search_from = 0usize;
    while let Some(relative) = opener_matches_from(text, &units, search_from) {
        let mut state = MaskState::default();
        let mut code = String::new();
        let mut at = relative;
        while at < units.len() {
            let newline = units[at..]
                .iter()
                .position(|unit| *unit == b'\n' as u16)
                .map(|offset| at + offset);
            let end = newline.unwrap_or(units.len());
            let slice = slice_utf16(text, at, end);
            let masked = mask_code_line(&slice, &SourceLanguage::Php, &mut state);
            let masked_units: Vec<u16> = masked.encode_utf16().collect();
            if let Some(close) = masked_units
                .windows(2)
                .position(|window| window == [b'?' as u16, b'>' as u16])
            {
                code.push_str(&slice_utf16(&masked, 0, close + 2));
                break;
            }
            code.push_str(&masked);
            let Some(newline) = newline else {
                break;
            };
            code.push('\n');
            at = newline + 1;
        }
        regions.push(Region {
            start: relative,
            code: code.clone(),
        });
        search_from = relative + utf16_len(&code);
    }
    regions
}

fn opener_matches_from(_text: &str, units: &[u16], from: usize) -> Option<usize> {
    let mut index = from;
    while index < units.len() {
        if units[index] == '<' as u16
            && index + 2 < units.len()
            && units[index + 1] == '?' as u16
            && units[index + 2] == '=' as u16
        {
            return Some(index);
        }
        if index + 4 < units.len()
            && units[index] == '<' as u16
            && units[index + 1] == '?' as u16
            && units[index + 2] == 'p' as u16
            && units[index + 3] == 'h' as u16
            && units[index + 4] == 'p' as u16
        {
            let boundary = units
                .get(index + 5)
                .is_none_or(|unit| !is_ascii_word(char::from_u32(*unit as u32).unwrap_or('\0')));
            if boundary {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

fn rename_calls(region: &Region, declared: &HashSet<String>, out: &mut Rewrite) {
    let names: Vec<&str> = RENAMES.iter().map(|(name, _)| *name).collect();
    for matched in call_matches(&region.code, &names) {
        let name = matched.name.to_ascii_lowercase();
        let Some((_, replacement)) = RENAMES.iter().find(|(from, _)| *from == name) else {
            continue;
        };
        if declared.contains(&name) {
            continue;
        }
        let start = region.start + matched.start;
        out.edits.push(Edit::new(
            start,
            start + name.len(),
            (*replacement).to_owned(),
        ));
    }
}

fn constant_calls(region: &Region, declared: &HashSet<String>, out: &mut Rewrite) {
    for matched in constant_calls_matches(&region.code) {
        let name = matched.name.to_ascii_lowercase();
        if declared.contains(&name) {
            continue;
        }
        let start = region.start + matched.start;
        let replacement = if name == "restore_include_path" {
            "ini_restore('include_path')"
        } else {
            "false"
        };
        out.edits.push(Edit::new(
            start,
            start + matched.end - matched.start,
            replacement,
        ));
    }
}

static REAL_CAST: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(&format!(
        r"(?i)(?<![A-Za-z0-9_$\]\)])\({}*real{}*\)",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s"),
    ))
    .expect("real cast pattern")
});
static FILTER_SANITIZE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"(?<![A-Za-z0-9_$>:])FILTER_SANITIZE_MAGIC_QUOTES(?![A-Za-z0-9_])")
        .expect("filter constant pattern")
});
static UNSET_CAST: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(&format!(
        r"(?i)(?<![A-Za-z0-9_$\]\)])\({}*unset{}*\)(?={}*\$)",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s"),
    ))
    .expect("unset cast pattern")
});

fn casts_and_constants(region: &Region, out: &mut Rewrite) {
    for matched in REAL_CAST.find_iter(&region.code).flatten() {
        let start = region.start + utf16_offset(&region.code, matched.start());
        let end = region.start + utf16_offset(&region.code, matched.end());
        out.edits.push(Edit::new(start, end, "(float)"));
    }
    for matched in FILTER_SANITIZE.find_iter(&region.code).flatten() {
        let start = region.start + utf16_offset(&region.code, matched.start());
        let end = region.start + utf16_offset(&region.code, matched.end());
        out.edits
            .push(Edit::new(start, end, "FILTER_SANITIZE_ADD_SLASHES"));
    }
    for matched in UNSET_CAST.find_iter(&region.code).flatten() {
        let start = region.start + utf16_offset(&region.code, matched.start());
        out.notes.push(Note {
            offset: start,
            reason: "The `(unset)` cast was removed; use `null`.".to_owned(),
        });
    }
}

fn closing(code: &str, open: usize) -> isize {
    let units: Vec<u16> = code.encode_utf16().collect();
    let mut depth = 0i64;
    let mut index = open;
    while index < units.len() {
        let character = char::from_u32(units[index] as u32).unwrap_or('\0');
        if matches!(character, '(' | '[' | '{') {
            depth += 1;
        } else if matches!(character, ')' | ']' | '}') {
            depth -= 1;
            if depth == 0 {
                return index as isize;
            }
        } else if character == ';' {
            return -1;
        }
        index += 1;
    }
    -1
}

static CURLY_OFFSET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\$[A-Za-z_\x{80}-\x{10FFFF}][A-Za-z0-9_\x{80}-\x{10FFFF}]*(?:(?:->|::\$)[A-Za-z0-9_]+|\[[^\[\]\n]*\])*\{",
    )
    .expect("curly offset pattern")
});

fn curly_offsets(region: &Region, text: &str, out: &mut Rewrite) {
    let matches: Vec<(usize, usize)> = CURLY_OFFSET
        .find_iter(&region.code)
        .map(|matched| {
            (
                utf16_offset(&region.code, matched.start()),
                utf16_offset(&region.code, matched.end()),
            )
        })
        .collect();
    let units: Vec<u16> = region.code.encode_utf16().collect();
    visit_curly(region, text, &units, &matches, out);
}

fn visit_curly(
    region: &Region,
    text: &str,
    units: &[u16],
    matches: &[(usize, usize)],
    out: &mut Rewrite,
) {
    for (_, end) in matches {
        let mut open = end - 1;
        loop {
            let close = closing(&region.code, open);
            let inner = if close == -1 {
                String::new()
            } else {
                slice_utf16(text, region.start + open + 1, region.start + close as usize)
            };
            if js_trim(&inner).is_empty() || inner.contains('\n') {
                break;
            }
            let close = close as usize;
            out.edits
                .push(Edit::new(region.start + open, region.start + open + 1, "["));
            out.edits.push(Edit::new(
                region.start + close,
                region.start + close + 1,
                "]",
            ));
            if units.get(close + 1) == Some(&(b'{' as u16)) {
                open = close + 1;
            } else {
                break;
            }
        }
    }
}

static CURLY_IN_STRINGS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\{\$[A-Za-z0-9_]+(?:(?:->[A-Za-z0-9_]+)|(?:\[[^\]\n]*\]))*\{[^{}\n]*\}\}")
        .expect("curly in strings pattern")
});

fn curly_in_strings(region: &Region, text: &str, out: &mut Rewrite) {
    let original = slice_utf16(text, region.start, region.start + utf16_len(&region.code));
    let code_units: Vec<u16> = region.code.encode_utf16().collect();
    for matched in CURLY_IN_STRINGS.find_iter(&original) {
        let start = utf16_offset(&original, matched.start());
        if code_units.get(start) != Some(&(b' ' as u16)) {
            continue;
        }
        out.notes.push(Note {
            offset: region.start + start,
            reason: "A curly brace offset inside a string.".to_owned(),
        });
    }
}

fn call_arguments(region: &Region, open: usize) -> Vec<(usize, usize)> {
    let close = closing(&region.code, open);
    if close == -1 {
        return Vec::new();
    }
    let close = close as usize;
    let units: Vec<u16> = region.code.encode_utf16().collect();
    let mut spans = Vec::new();
    let mut start = open + 1;
    let mut depth = 0i64;
    let mut index = start;
    while index <= close {
        let character =
            char::from_u32(units.get(index).copied().unwrap_or(0) as u32).unwrap_or('\0');
        if index == close || (depth == 0 && character == ',') {
            spans.push((region.start + start, region.start + index));
            start = index + 1;
        } else if matches!(character, '(' | '[' | '{') {
            depth += 1;
        } else if matches!(character, ')' | ']' | '}') {
            depth -= 1;
        }
        index += 1;
    }
    spans
}

static PLAIN_STRING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"\A(?:'(?:[^'\\]|\\[^\r\n\x{2028}\x{2029}])*'|"(?:[^"\\$]|\\[^\r\n\x{2028}\x{2029}])*")\z"#,
    )
    .expect("plain string pattern")
});

fn reversed_implode(region: &Region, text: &str, declared: &HashSet<String>, out: &mut Rewrite) {
    for matched in call_matches(&region.code, &["implode", "join"]) {
        if declared.contains(&matched.name) {
            continue;
        }
        let units: Vec<u16> = region.code.encode_utf16().collect();
        let Some(relative_open) = units
            .iter()
            .enumerate()
            .skip(matched.start)
            .find(|(_, unit)| **unit == b'(' as u16)
            .map(|(index, _)| index)
        else {
            continue;
        };
        let spans = call_arguments(region, relative_open);
        if spans.len() != 2 {
            continue;
        }
        let values: Vec<(usize, usize, String)> = spans
            .iter()
            .map(|(start, end)| {
                let raw = slice_utf16(text, *start, *end);
                let value = js_trim(&raw).to_owned();
                let from = *start + utf16_offset(&raw, raw.find(&value).unwrap_or(0));
                (from, from + utf16_len(&value), value)
            })
            .collect();
        let first = &values[0];
        let second = &values[1];
        if first.2.starts_with(['\'', '"']) || !PLAIN_STRING.is_match(&second.2) {
            continue;
        }
        out.edits
            .push(Edit::new(first.0, first.1, second.2.clone()));
        out.edits
            .push(Edit::new(second.0, second.1, first.2.clone()));
    }
}

fn manual_calls(region: &Region, declared: &HashSet<String>, out: &mut Rewrite) {
    let names: Vec<&str> = MANUAL
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| *name != "__autoload")
        .collect();
    let mut all: Vec<(usize, String)> = call_matches(&region.code, &names)
        .into_iter()
        .map(|matched| (matched.start, matched.name))
        .collect();
    all.extend(
        declaration_matches(&region.code)
            .into_iter()
            .map(|matched| (matched.start, matched.name)),
    );
    for (start, raw_name) in all {
        let name = raw_name.to_ascii_lowercase();
        if declared.contains(&name) && name != "__autoload" {
            continue;
        }
        let detail = MANUAL
            .iter()
            .find(|(candidate, _)| *candidate == name)
            .map(|(_, reason)| *reason)
            .unwrap_or("it needs a manual change");
        out.notes.push(Note {
            offset: region.start + start,
            reason: format!("`{name}` was removed: {detail}."),
        });
    }
}

/// Rewrites what PHP 8 removed with one spelling and lists the rest.
pub fn rewrite(source: &Source, declared: &HashSet<String>) -> Rewrite {
    let mut out = Rewrite::default();
    for region in &source.regions {
        rename_calls(region, declared, &mut out);
        constant_calls(region, declared, &mut out);
        casts_and_constants(region, &mut out);
        curly_offsets(region, &source.text, &mut out);
        curly_in_strings(region, &source.text, &mut out);
        reversed_implode(region, &source.text, declared, &mut out);
        manual_calls(region, declared, &mut out);
    }
    out
}

static DECLARED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?-u:\b)function{}+&?([A-Za-z0-9_]+){}*\(",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s"),
    ))
    .expect("declared function pattern")
});

fn declared_functions(sources: &[Source]) -> HashSet<String> {
    let mut names = HashSet::new();
    for source in sources {
        for region in &source.regions {
            for captured in DECLARED.captures_iter(&region.code) {
                let name = captured
                    .get(1)
                    .map(|matched| matched.as_str().to_ascii_lowercase())
                    .unwrap_or_default();
                if name != "__autoload" {
                    names.insert(name);
                }
            }
        }
    }
    names
}

fn php_sources(
    root: &str,
    refuse: &mut dyn FnMut(&crate::types::Finding, &str),
) -> CoreResult<Vec<Source>> {
    let entries = source_files(root, &json!({"include": ["php"]}), None)?;
    let mut paths: Vec<String> = entries
        .iter()
        .filter_map(|entry| entry.get("path").and_then(|value| value.as_str()))
        .filter(|path| !checkout_source_ignored(path))
        .map(str::to_owned)
        .collect();
    paths.sort_by(|left, right| locale_compare(left, right));
    let mut sources = Vec::new();
    for path in paths {
        match read_repository_file(root, &path, "source file") {
            Ok(text) => {
                let regions = php_regions(&text);
                sources.push(Source {
                    path,
                    text,
                    regions,
                });
            }
            Err(reason) => {
                refusal_at(
                    refuse,
                    RULE_ID,
                    RULE_TITLE,
                    Severity::High,
                    SourceLanguage::Php,
                    SourceLocation {
                        path,
                        line: None,
                        column: None,
                        json_pointer: None,
                    },
                    &reason,
                );
            }
        }
    }
    Ok(sources)
}

/// Plans the PHP 8 rewrites for every repository file in the scan result.
pub fn plan_with_refuse(
    result: &ScanResult,
    refuse: &mut dyn FnMut(&crate::types::Finding, &str),
) -> CoreResult<Vec<TrackedPatch>> {
    let sources = php_sources(&result.root, refuse)?;
    let declared = declared_functions(&sources);
    let mut patches = Vec::new();
    for source in &sources {
        let rewrite = rewrite(source, &declared);
        for note in &rewrite.notes {
            let before = slice_utf16(&source.text, 0, note.offset);
            let lines: Vec<&str> = before.split('\n').collect();
            let line = lines.len();
            let column = lines.last().map_or(0, |last| utf16_len(last)) + 1;
            refusal_at(
                refuse,
                RULE_ID,
                RULE_TITLE,
                Severity::High,
                SourceLanguage::Php,
                SourceLocation {
                    path: source.path.clone(),
                    line: Some(line as f64),
                    column: Some(column as f64),
                    json_pointer: None,
                },
                &note.reason,
            );
        }
        if let Some(patch) = patch_for(&source.path, &source.text, &rewrite.edits, false) {
            patches.push(patch);
        }
    }
    Ok(patches)
}

pub fn plan(result: &ScanResult) -> CoreResult<Vec<FilePatch>> {
    Ok(plan_with_refuse(result, &mut |_, _| {})?
        .into_iter()
        .map(TrackedPatch::into_patch)
        .collect())
}

#[allow(dead_code)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_stop_at_the_first_close_tag() {
        let text = "<?php echo \"?>\"; ?>\n";
        let regions = php_regions(text);
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].start, 0);
        assert_eq!(regions[0].code, "<?php echo     ; ?>");
    }

    #[test]
    fn rewrites_renames_and_records_manual_calls() {
        let source = Source {
            path: "a.php".to_owned(),
            text: "<?php is_real($x); create_function('', ''); ?>".to_owned(),
            regions: Vec::new(),
        };
        let mut source = source;
        source.regions = php_regions(&source.text);
        let declared: HashSet<String> = HashSet::new();
        let rewrite = rewrite(&source, &declared);
        let text =
            crate::port::fix::codemods::shared::edits::apply_edits(&source.text, &rewrite.edits);
        assert!(text.contains("is_float($x)"));
        assert_eq!(rewrite.notes.len(), 1);
        assert_eq!(
            rewrite.notes[0].reason,
            "`create_function` was removed: rewrite it as a closure; the code is a string."
        );
    }
}
