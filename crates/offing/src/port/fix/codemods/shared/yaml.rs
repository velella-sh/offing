//! Package-local YAML reader for the codemod helpers that preserve source spans.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::port::fix::codemods::shared::edits::utf16_offset;
use crate::port::required::js_trim;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarType {
    Plain,
    QuoteSingle,
    QuoteDouble,
    BlockLiteral,
    BlockFolded,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScalarValue {
    String(String),
    Number(f64),
    Bool(bool),
    Null,
}

impl ScalarValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_js_string(&self) -> String {
        match self {
            Self::String(text) => text.clone(),
            Self::Number(number) => crate::port::required::js_number(*number),
            Self::Bool(value) => value.to_string(),
            Self::Null => "null".to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scalar {
    pub value: ScalarValue,
    pub source: Option<String>,
    pub scalar_type: ScalarType,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub key: Node,
    pub value: Node,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Scalar(Scalar),
    Map(Vec<Pair>),
    Seq(Vec<Node>),
    Alias(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    /// UTF-16 `[start, token end]`.
    pub range: (usize, usize),
    pub anchor: Option<String>,
    pub tag: Option<String>,
    pub flow: bool,
}

impl Node {
    pub fn scalar(&self) -> Option<&Scalar> {
        match &self.kind {
            NodeKind::Scalar(scalar) => Some(scalar),
            _ => None,
        }
    }

    pub fn is_scalar(&self) -> bool {
        matches!(self.kind, NodeKind::Scalar(_))
    }

    pub fn is_map(&self) -> bool {
        matches!(self.kind, NodeKind::Map(_))
    }

    pub fn is_seq(&self) -> bool {
        matches!(self.kind, NodeKind::Seq(_))
    }

    pub fn is_alias(&self) -> bool {
        matches!(self.kind, NodeKind::Alias(_))
    }

    pub fn map_entries(&self) -> Option<&[Pair]> {
        match &self.kind {
            NodeKind::Map(entries) => Some(entries),
            _ => None,
        }
    }

    pub fn seq_items(&self) -> Option<&[Node]> {
        match &self.kind {
            NodeKind::Seq(items) => Some(items),
            _ => None,
        }
    }

    pub fn map_get(&self, key: &str) -> Option<&Node> {
        let entries = self.map_entries()?;
        entries.iter().find_map(|pair| {
            pair.key
                .scalar()
                .filter(|scalar| scalar.value.as_js_string() == key)
                .map(|_| &pair.value)
        })
    }

    pub fn map_has(&self, key: &str) -> bool {
        self.map_get(key).is_some()
    }

    pub fn scalar_string(&self) -> Option<&str> {
        self.scalar().and_then(|scalar| match &scalar.value {
            ScalarValue::String(text) => Some(text.as_str()),
            _ => None,
        })
    }

    pub fn runtime_input_text(&self) -> Option<String> {
        let scalar = self.scalar()?;
        match &scalar.value {
            ScalarValue::String(text) => Some(js_trim(text).to_owned()),
            ScalarValue::Number(_) => scalar
                .source
                .as_deref()
                .map(|text| js_trim(text).to_owned()),
            _ => None,
        }
    }

    pub fn literal_string(&self) -> Option<String> {
        let scalar = self.scalar()?;
        let text = scalar.value.as_str()?.to_owned();
        Some(text)
    }

    pub fn visit_scalars<'a>(&'a self, out: &mut Vec<&'a Node>) {
        match &self.kind {
            NodeKind::Scalar(_) => out.push(self),
            NodeKind::Map(entries) => {
                for pair in entries {
                    pair.key.visit_scalars(out);
                    pair.value.visit_scalars(out);
                }
            }
            NodeKind::Seq(items) => {
                for item in items {
                    item.visit_scalars(out);
                }
            }
            NodeKind::Alias(_) => {}
        }
    }
}

#[derive(Clone, Debug)]
pub struct Document {
    pub contents: Option<Node>,
    pub anchors: HashMap<String, Node>,
    pub errors: bool,
}

impl Document {
    pub fn is_anchored(&self) -> bool {
        self.has_aliases() || self.has_anchors() || !self.anchors.is_empty()
    }

    pub fn has_aliases(&self) -> bool {
        fn visit(node: &Node) -> bool {
            match &node.kind {
                NodeKind::Alias(_) => true,
                NodeKind::Scalar(_) => false,
                NodeKind::Map(entries) => entries
                    .iter()
                    .any(|pair| visit(&pair.key) || visit(&pair.value)),
                NodeKind::Seq(items) => items.iter().any(visit),
            }
        }
        self.contents.as_ref().is_some_and(visit)
    }

    pub fn has_anchors(&self) -> bool {
        fn visit(node: &Node) -> bool {
            if node.anchor.is_some() {
                return true;
            }
            match &node.kind {
                NodeKind::Scalar(_) | NodeKind::Alias(_) => false,
                NodeKind::Map(entries) => entries
                    .iter()
                    .any(|pair| visit(&pair.key) || visit(&pair.value)),
                NodeKind::Seq(items) => items.iter().any(visit),
            }
        }
        self.contents.as_ref().is_some_and(visit)
    }
}

#[derive(Clone, Debug)]
pub struct LineCounter {
    starts: Vec<usize>,
}

impl LineCounter {
    pub fn new(contents: &str) -> Self {
        let mut starts = vec![0usize];
        for (index, byte) in contents.bytes().enumerate() {
            if byte == b'\n' {
                starts.push(utf16_offset(contents, index + 1));
            }
        }
        Self { starts }
    }

    pub fn line_pos(&self, offset: usize) -> (usize, usize) {
        let mut low = 0usize;
        let mut high = self.starts.len().saturating_sub(1);
        while low < high {
            let middle = (low + high).div_ceil(2);
            if self.starts[middle] <= offset {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        (low + 1, offset.saturating_sub(self.starts[low]) + 1)
    }
}

#[derive(Clone, Copy)]
struct Line<'a> {
    start: usize,
    text: &'a str,
    indent: usize,
    document_start_content: bool,
}

fn make_line(source: &str, start: usize, end: usize) -> Line<'_> {
    let mut start = start;
    if start == 0 && source[start..end].starts_with('\u{feff}') {
        start += '\u{feff}'.len_utf8();
    }
    let text = &source[start..end];
    Line {
        start,
        text,
        indent: text.bytes().take_while(|byte| *byte == b' ').count(),
        document_start_content: false,
    }
}

fn make_lines(source: &str) -> Vec<Line<'_>> {
    let mut lines = Vec::new();
    let bytes = source.as_bytes();
    let mut start = 0usize;
    let mut index = 0usize;
    loop {
        if index >= bytes.len() {
            if start < bytes.len() || (bytes.is_empty() && lines.is_empty()) {
                lines.push(make_line(source, start, bytes.len()));
            }
            break;
        }
        if bytes[index] == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(make_line(source, start, end));
            start = index + 1;
        }
        index += 1;
    }
    lines
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty() || line.trim_start().starts_with('#')
}

fn is_document_end(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("...") else {
        return false;
    };
    rest.is_empty()
        || (rest.starts_with([' ', '\t'])
            && matches!(
                rest.trim_start_matches([' ', '\t']).as_bytes().first(),
                None | Some(b'#')
            ))
}

fn is_document_start(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("---") else {
        return false;
    };
    rest.is_empty() || rest.starts_with([' ', '\t'])
}

fn find_mapping_colon(content: &str) -> Option<usize> {
    let bytes = content.as_bytes();
    let mut index = 0usize;
    let mut quote: Option<u8> = None;
    let mut bracket_depth = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(active) = quote {
            if active == b'"' && byte == b'\\' {
                index += 2;
                continue;
            }
            if active == b'\'' && byte == b'\'' && bytes.get(index + 1) == Some(&b'\'') {
                index += 2;
                continue;
            }
            if byte == active {
                quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'[' | b'{' => bracket_depth += 1,
            b']' | b'}' => bracket_depth = bracket_depth.saturating_sub(1),
            b'#' if index == 0 || bytes[index - 1].is_ascii_whitespace() => break,
            b':' if bracket_depth == 0 => {
                let next = bytes.get(index + 1).copied();
                if next.is_none() || next.is_some_and(|c| c.is_ascii_whitespace()) {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn is_seq_line(content: &str) -> bool {
    content == "-"
        || content
            .strip_prefix('-')
            .is_some_and(|rest| rest.starts_with([' ', '\t']))
}

static INT_DEC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[-+]?[0-9]+$").unwrap());
static INT_OCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^0o[0-7]+$").unwrap());
static INT_HEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^0x[0-9a-fA-F]+$").unwrap());
static FLOAT_NAN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[-+]?\.(?:inf|Inf|INF)|\.nan|\.NaN|\.NAN)$").unwrap());
static FLOAT_EXP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)[eE][-+]?[0-9]+$").unwrap()
});
static FLOAT_DEC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[-+]?(?:\.[0-9]+|[0-9]+\.[0-9]*)$").unwrap());

fn parse_radix_number(digits: &str, radix: f64) -> f64 {
    let mut value = 0.0f64;
    for character in digits.chars() {
        let Some(digit) = character.to_digit(radix as u32) else {
            return f64::NAN;
        };
        value = value * radix + f64::from(digit);
    }
    value
}

fn parse_float_number(raw: &str) -> f64 {
    let mut text = raw.to_owned();
    let negative = text.starts_with('-');
    if text.starts_with(['-', '+']) {
        text.remove(0);
    }
    let exponent = text.find(['e', 'E']);
    let mantissa_end = exponent.unwrap_or(text.len());
    if text[..mantissa_end].starts_with('.') {
        text.insert(0, '0');
    }
    let exponent = text.find(['e', 'E']);
    let mantissa_end = exponent.unwrap_or(text.len());
    if mantissa_end > 0 && text[..mantissa_end].ends_with('.') {
        text.insert(mantissa_end, '0');
    }
    let normalized = if negative { format!("-{text}") } else { text };
    normalized.parse::<f64>().unwrap_or(f64::NAN)
}

fn resolve_plain(raw: &str) -> ScalarValue {
    match raw {
        "" | "~" | "null" | "Null" | "NULL" => return ScalarValue::Null,
        "true" | "True" | "TRUE" => return ScalarValue::Bool(true),
        "false" | "False" | "FALSE" => return ScalarValue::Bool(false),
        _ => {}
    }
    if INT_OCT.is_match(raw) {
        return ScalarValue::Number(parse_radix_number(&raw[2..], 8.0));
    }
    if INT_DEC.is_match(raw) {
        return ScalarValue::Number(raw.parse::<f64>().unwrap_or(f64::NAN));
    }
    if INT_HEX.is_match(raw) {
        return ScalarValue::Number(parse_radix_number(&raw[2..], 16.0));
    }
    if FLOAT_NAN.is_match(raw) {
        let value = if raw.to_ascii_lowercase().ends_with("nan") {
            f64::NAN
        } else if raw.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
        return ScalarValue::Number(value);
    }
    if FLOAT_EXP.is_match(raw) || FLOAT_DEC.is_match(raw) {
        return ScalarValue::Number(parse_float_number(raw));
    }
    ScalarValue::String(raw.to_owned())
}

fn plain_scalar(raw: &str) -> Scalar {
    Scalar {
        value: resolve_plain(raw),
        source: Some(raw.to_owned()),
        scalar_type: ScalarType::Plain,
    }
}

fn null_node(byte_start: usize, byte_end: usize, source: &str) -> Node {
    Node {
        kind: NodeKind::Scalar(plain_scalar("")),
        range: (
            utf16_offset(source, byte_start),
            utf16_offset(source, byte_end),
        ),
        anchor: None,
        tag: None,
        flow: false,
    }
}

fn char_at(source: &str, index: usize) -> Option<char> {
    source.get(index..).and_then(|rest| rest.chars().next())
}

fn scan_quoted_end(source: &str, start: usize, limit: usize, quote: char) -> Option<usize> {
    let mut index = start + 1;
    while index < limit {
        let character = char_at(source, index)?;
        if quote == '"' && character == '\\' {
            index += 1;
            if index < limit {
                index += char_at(source, index)?.len_utf8();
            }
            continue;
        }
        if character == quote {
            if quote == '\'' && char_at(source, index + 1) == Some('\'') {
                index += 2;
                continue;
            }
            return Some(index + 1);
        }
        index += character.len_utf8();
    }
    None
}

fn fold_newline(content: &str, offset: usize) -> (String, usize) {
    let mut fold = String::new();
    let mut position = offset;
    while let Some(character) = char_at(content, position + 1) {
        if !matches!(character, ' ' | '\t' | '\n' | '\r') {
            break;
        }
        if character == '\r' && char_at(content, position + 2) != Some('\n') {
            break;
        }
        if character == '\n' {
            fold.push('\n');
        }
        position += 1;
    }
    if fold.is_empty() {
        fold.push(' ');
    }
    (fold, position)
}

fn double_quoted_value(content: &str) -> (String, bool) {
    let mut out = String::new();
    let mut valid = true;
    let mut index = 0usize;
    while index < content.len() {
        let character = char_at(content, index).unwrap_or('\0');
        if character == '\r' && char_at(content, index + 1) == Some('\n') {
            index += 1;
            continue;
        }
        if character == '\n' {
            let (fold, position) = fold_newline(content, index);
            out.push_str(&fold);
            index = position + 1;
            continue;
        }
        if character == '\\' {
            let escape_start = index;
            index += 1;
            let Some(next) = char_at(content, index) else {
                valid = false;
                out.push('\\');
                break;
            };
            let mapped = match next {
                '0' => Some('\0'),
                'a' => Some('\u{7}'),
                'b' => Some('\u{8}'),
                'e' => Some('\u{1b}'),
                'f' => Some('\u{c}'),
                'n' => Some('\n'),
                'r' => Some('\r'),
                't' => Some('\t'),
                'v' => Some('\u{b}'),
                'N' => Some('\u{85}'),
                '_' => Some('\u{a0}'),
                'L' => Some('\u{2028}'),
                'P' => Some('\u{2029}'),
                ' ' => Some(' '),
                '"' => Some('"'),
                '/' => Some('/'),
                '\\' => Some('\\'),
                '\t' => Some('\t'),
                _ => None,
            };
            if let Some(decoded) = mapped {
                out.push(decoded);
                index += next.len_utf8();
                continue;
            }
            if next == '\n' || (next == '\r' && char_at(content, index + 1) == Some('\n')) {
                index += next.len_utf8();
                if next == '\r' && char_at(content, index) == Some('\n') {
                    index += 1;
                }
                while matches!(char_at(content, index), Some(' ' | '\t')) {
                    index += 1;
                }
                continue;
            }
            if matches!(next, 'x' | 'u' | 'U') {
                let length = match next {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                index += 1;
                let start = index;
                let end = (index + length).min(content.len());
                let code_text = &content[start..end];
                let ok = end - start == length
                    && code_text.chars().all(|digit| digit.is_ascii_hexdigit());
                let decoded = ok
                    .then(|| u32::from_str_radix(code_text, 16).ok())
                    .flatten();
                if let Some(mut code) = decoded {
                    index = end;
                    if (0xd800..=0xdbff).contains(&code)
                        && content[index..].starts_with("\\u")
                        && index + 6 <= content.len()
                        && let Ok(low) = u32::from_str_radix(&content[index + 2..index + 6], 16)
                        && (0xdc00..=0xdfff).contains(&low)
                    {
                        code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                        index += 6;
                    }
                    if let Some(character) = char::from_u32(code) {
                        out.push(character);
                    } else {
                        valid = false;
                    }
                    continue;
                }
                valid = false;
                let raw_end = (escape_start + 2 + length).min(content.len());
                out.push_str(&content[escape_start..raw_end]);
                index = raw_end;
                continue;
            }
            valid = false;
            out.push('\\');
            out.push(next);
            index += next.len_utf8();
            continue;
        }
        if character == ' ' || character == '\t' {
            let start = index;
            while matches!(char_at(content, index), Some(' ' | '\t')) {
                index += 1;
            }
            let next = char_at(content, index);
            let before_newline = next == Some('\n')
                || (next == Some('\r') && char_at(content, index + 1) == Some('\n'));
            if !before_newline {
                out.push_str(&content[start..index]);
            }
            continue;
        }
        out.push(character);
        index += character.len_utf8();
    }
    (out, valid)
}

fn unfold_lines(content: &str) -> String {
    if !content.contains('\n') {
        return content.to_owned();
    }
    let mut lines: Vec<&str> = Vec::new();
    let mut start = 0usize;
    while let Some(relative) = content[start..].find('\n') {
        let newline = start + relative;
        let mut line = &content[start..newline];
        if line.ends_with('\r') {
            line = &line[..line.len() - 1];
        }
        lines.push(line);
        start = newline + 1;
    }
    let last_line = &content[start..];
    let first = lines[0].trim_end_matches([' ', '\t']);
    let mut result = first.to_owned();
    let mut separator = " ";
    for line in lines.iter().skip(1) {
        let trimmed = line.trim_matches([' ', '\t']);
        if trimmed.is_empty() {
            if separator == "\n" {
                result.push_str(separator);
            } else {
                separator = "\n";
            }
        } else {
            result.push_str(separator);
            result.push_str(trimmed);
            separator = " ";
        }
    }
    result.push_str(separator);
    result.push_str(last_line.trim_start_matches([' ', '\t']));
    result
}

fn apply_scalar_tag(node: &mut Node, tag: &str) {
    let NodeKind::Scalar(scalar) = &mut node.kind else {
        return;
    };
    let raw = match &scalar.value {
        ScalarValue::String(text) => text.clone(),
        _ => scalar
            .source
            .clone()
            .unwrap_or_else(|| scalar.value.as_js_string()),
    };
    let canonical = tag
        .strip_prefix("!!")
        .map(|name| format!("tag:yaml.org,2002:{name}"));
    let resolved = match canonical.as_deref() {
        Some("tag:yaml.org,2002:str") => Some(ScalarValue::String(raw)),
        Some("tag:yaml.org,2002:int") => match resolve_plain(&raw) {
            ScalarValue::Number(number) => Some(ScalarValue::Number(number)),
            _ => None,
        },
        Some("tag:yaml.org,2002:float") => match resolve_plain(&raw) {
            ScalarValue::Number(number) => Some(ScalarValue::Number(number)),
            _ => None,
        },
        Some("tag:yaml.org,2002:bool") => match resolve_plain(&raw) {
            ScalarValue::Bool(value) => Some(ScalarValue::Bool(value)),
            _ => None,
        },
        Some("tag:yaml.org,2002:null") => Some(ScalarValue::Null),
        None if tag.starts_with('!') && !tag.starts_with("!<") => Some(ScalarValue::String(raw)),
        _ => None,
    };
    if let Some(value) = resolved {
        scalar.value = value;
    }
}

fn parse_double_quoted(source: &str, start: usize, limit: usize) -> (String, usize, bool) {
    if let Some(end) = scan_quoted_end(source, start, limit, '"') {
        let content = &source[start + 1..end - 1];
        let (value, valid) = double_quoted_value(content);
        return (value, end, valid);
    }
    (String::new(), limit, false)
}

fn parse_single_quoted(source: &str, start: usize, limit: usize) -> (String, usize, bool) {
    if let Some(end) = scan_quoted_end(source, start, limit, '\'') {
        let content = &source[start + 1..end - 1];
        let value = unfold_lines(content).replace("''", "'");
        return (value, end, true);
    }
    (String::new(), limit, false)
}

fn parse_scalar_token(source: &str, start: usize, limit: usize) -> (Scalar, usize, bool) {
    let first = source[start..].chars().next().unwrap_or(' ');
    if first == '"' {
        let (value, end, valid) = parse_double_quoted(source, start, limit);
        return (
            Scalar {
                value: ScalarValue::String(value),
                source: None,
                scalar_type: ScalarType::QuoteDouble,
            },
            end,
            valid,
        );
    }
    if first == '\'' {
        let (value, end, valid) = parse_single_quoted(source, start, limit);
        return (
            Scalar {
                value: ScalarValue::String(value),
                source: None,
                scalar_type: ScalarType::QuoteSingle,
            },
            end,
            valid,
        );
    }
    let bytes = source.as_bytes();
    let mut end = limit.min(source.len());
    let mut index = start;
    while index < end {
        let byte = bytes[index];
        if byte == b'#' && index > start && bytes[index - 1].is_ascii_whitespace() {
            end = index;
            break;
        }
        index += 1;
    }
    let raw = source[start..end].trim_end_matches([' ', '\t']);
    (plain_scalar(raw), start + raw.len(), true)
}

fn parse_quoted_or_plain(source: &str, start: usize, limit: usize) -> (Scalar, usize, bool) {
    parse_scalar_token(source, start, limit)
}

fn plain_scalar_text(source: &str, start: usize, limit: usize) -> (Scalar, usize, bool) {
    if source[start..].starts_with('"') || source[start..].starts_with('\'') {
        return parse_quoted_or_plain(source, start, limit);
    }
    let mut end = start;
    while end < limit {
        let ch = source[end..].chars().next().unwrap_or(' ');
        if matches!(ch, ',' | ']' | '}' | '\n' | '\r') {
            break;
        }
        if ch == '#' && end > start {
            let previous = source[..end].chars().next_back().unwrap_or(' ');
            if previous.is_whitespace() {
                break;
            }
        }
        if ch == ':'
            && source[end + 1..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
        {
            break;
        }
        end += ch.len_utf8();
    }
    let raw = source[start..end].trim_end_matches([' ', '\t']);
    (plain_scalar(raw), start + raw.len(), true)
}

struct FlowParser<'a, 'b> {
    source: &'a str,
    pos: usize,
    anchors: &'b mut HashMap<String, Node>,
    depth: usize,
}

impl FlowParser<'_, '_> {
    fn skip_ws(&mut self) {
        let bytes = self.source.as_bytes();
        while self.pos < bytes.len() {
            let byte = bytes[self.pos];
            match byte {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                b'#' if self.pos == 0 || bytes[self.pos - 1].is_ascii_whitespace() => {
                    while self.pos < bytes.len() && bytes[self.pos] != b'\n' {
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn apply_meta(
        node: &mut Node,
        anchor: Option<String>,
        tag: Option<String>,
        anchors: &mut HashMap<String, Node>,
    ) {
        node.anchor = anchor.clone();
        node.tag = tag;
        if let Some(name) = anchor {
            anchors.insert(name, node.clone());
        }
    }

    fn parse_prefix(&mut self) -> (Option<String>, Option<String>) {
        let mut anchor = None;
        let mut tag = None;
        loop {
            self.skip_ws();
            let rest = &self.source[self.pos..];
            if let Some(after) = rest.strip_prefix('&') {
                let len = after
                    .find(|c: char| c.is_whitespace() || matches!(c, ',' | ']' | '}' | '[' | '{'))
                    .unwrap_or(after.len());
                if len > 0 {
                    anchor = Some(after[..len].to_owned());
                    self.pos += 1 + len;
                    continue;
                }
            }
            if rest.starts_with('!') {
                let len = rest
                    .find(|c: char| c.is_whitespace() || matches!(c, ',' | ']' | '}'))
                    .unwrap_or(rest.len());
                tag = Some(rest[..len].to_owned());
                self.pos += len;
                continue;
            }
            break;
        }
        (anchor, tag)
    }

    fn parse_value(&mut self) -> Option<Node> {
        self.depth += 1;
        if self.depth > 64 {
            return None;
        }
        self.skip_ws();
        if self.pos >= self.source.len() {
            self.depth -= 1;
            return None;
        }
        let (anchor, tag) = self.parse_prefix();
        self.skip_ws();
        let byte = self.source.as_bytes().get(self.pos).copied()?;
        let result = match byte {
            b'[' => self.parse_seq(),
            b'{' => self.parse_map(),
            b'"' => {
                let start = self.pos;
                let (value, end, valid) =
                    parse_double_quoted(self.source, start, self.source.len());
                if !valid {
                    self.depth -= 1;
                    return None;
                }
                self.pos = end;
                let mut node = Node {
                    kind: NodeKind::Scalar(Scalar {
                        value: ScalarValue::String(value),
                        source: None,
                        scalar_type: ScalarType::QuoteDouble,
                    }),
                    range: (
                        utf16_offset(self.source, start),
                        utf16_offset(self.source, end),
                    ),
                    anchor: None,
                    tag: None,
                    flow: true,
                };
                Self::apply_meta(&mut node, anchor.clone(), tag.clone(), self.anchors);
                Some(node)
            }
            b'\'' => {
                let start = self.pos;
                let (value, end, valid) =
                    parse_single_quoted(self.source, start, self.source.len());
                if !valid {
                    self.depth -= 1;
                    return None;
                }
                self.pos = end;
                let mut node = Node {
                    kind: NodeKind::Scalar(Scalar {
                        value: ScalarValue::String(value),
                        source: None,
                        scalar_type: ScalarType::QuoteSingle,
                    }),
                    range: (
                        utf16_offset(self.source, start),
                        utf16_offset(self.source, end),
                    ),
                    anchor: None,
                    tag: None,
                    flow: true,
                };
                Self::apply_meta(&mut node, anchor.clone(), tag.clone(), self.anchors);
                Some(node)
            }
            b'*' => {
                let start = self.pos;
                self.pos += 1;
                let name_start = self.pos;
                while let Some(ch) = self.source[self.pos..].chars().next() {
                    if ch.is_whitespace() || matches!(ch, ',' | ']' | '}') {
                        break;
                    }
                    self.pos += ch.len_utf8();
                }
                let name = self.source[name_start..self.pos].to_owned();
                let mut node = Node {
                    kind: NodeKind::Alias(name),
                    range: (
                        utf16_offset(self.source, start),
                        utf16_offset(self.source, self.pos),
                    ),
                    anchor: None,
                    tag: None,
                    flow: true,
                };
                Self::apply_meta(&mut node, anchor.clone(), tag.clone(), self.anchors);
                Some(node)
            }
            _ => {
                let start = self.pos;
                let (scalar, end, valid) = plain_scalar_text(self.source, start, self.source.len());
                if !valid {
                    self.depth -= 1;
                    return None;
                }
                if end == start {
                    self.pos += 1;
                    None
                } else {
                    self.pos = end;
                    let mut node = Node {
                        kind: NodeKind::Scalar(scalar),
                        range: (
                            utf16_offset(self.source, start),
                            utf16_offset(self.source, end),
                        ),
                        anchor: None,
                        tag: None,
                        flow: true,
                    };
                    Self::apply_meta(&mut node, anchor.clone(), tag.clone(), self.anchors);
                    Some(node)
                }
            }
        };
        if let Some(mut node) = result {
            if let Some(name) = tag.as_deref() {
                apply_scalar_tag(&mut node, name);
            }
            Some(node)
        } else {
            None
        }
    }

    fn parse_seq(&mut self) -> Option<Node> {
        let start = self.pos;
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.source[self.pos..].starts_with(']') {
                self.pos += 1;
                break;
            }
            if self.pos >= self.source.len() {
                return None;
            }
            let item = self.parse_value()?;
            items.push(item);
            self.skip_ws();
            if self.source[self.pos..].starts_with(',') {
                self.pos += 1;
                continue;
            }
            if self.source[self.pos..].starts_with(']') {
                self.pos += 1;
                break;
            }
            return None;
        }
        let node = Node {
            kind: NodeKind::Seq(items),
            range: (
                utf16_offset(self.source, start),
                utf16_offset(self.source, self.pos),
            ),
            anchor: None,
            tag: None,
            flow: true,
        };
        Some(node)
    }

    fn parse_map(&mut self) -> Option<Node> {
        let start = self.pos;
        self.pos += 1;
        let mut pairs = Vec::new();
        loop {
            self.skip_ws();
            if self.source[self.pos..].starts_with('}') {
                self.pos += 1;
                break;
            }
            if self.pos >= self.source.len() {
                return None;
            }
            let key_start = self.pos;
            let (key_scalar, key_end) = {
                let first = self.source[self.pos..].chars().next()?;
                if first == '"' {
                    let (value, end, valid) =
                        parse_double_quoted(self.source, self.pos, self.source.len());
                    if !valid {
                        return None;
                    }
                    self.pos = end;
                    (
                        Scalar {
                            value: ScalarValue::String(value),
                            source: None,
                            scalar_type: ScalarType::QuoteDouble,
                        },
                        end,
                    )
                } else if first == '\'' {
                    let (value, end, valid) =
                        parse_single_quoted(self.source, self.pos, self.source.len());
                    if !valid {
                        return None;
                    }
                    self.pos = end;
                    (
                        Scalar {
                            value: ScalarValue::String(value),
                            source: None,
                            scalar_type: ScalarType::QuoteSingle,
                        },
                        end,
                    )
                } else {
                    let mut end = self.pos;
                    while end < self.source.len() {
                        let ch = self.source[end..].chars().next()?;
                        if matches!(ch, ':' | ',' | '}' | ']' | '\n') {
                            break;
                        }
                        end += ch.len_utf8();
                    }
                    let raw = self.source[self.pos..end].trim_end_matches([' ', '\t']);
                    self.pos = end;
                    (plain_scalar(raw), self.pos)
                }
            };
            let key_node = Node {
                kind: NodeKind::Scalar(key_scalar),
                range: (
                    utf16_offset(self.source, key_start),
                    utf16_offset(self.source, key_end),
                ),
                anchor: None,
                tag: None,
                flow: true,
            };
            self.skip_ws();
            if !self.source[self.pos..].starts_with(':') {
                return None;
            }
            self.pos += 1;
            self.skip_ws();
            let value = if self.pos < self.source.len()
                && !self.source[self.pos..].starts_with(',')
                && !self.source[self.pos..].starts_with('}')
            {
                self.parse_value()?
            } else {
                null_node(self.pos, self.pos, self.source)
            };
            pairs.push(Pair {
                key: key_node,
                value,
            });
            self.skip_ws();
            if self.source[self.pos..].starts_with(',') {
                self.pos += 1;
                continue;
            }
            if self.source[self.pos..].starts_with('}') {
                self.pos += 1;
                break;
            }
            return None;
        }
        Some(Node {
            kind: NodeKind::Map(pairs),
            range: (
                utf16_offset(self.source, start),
                utf16_offset(self.source, self.pos),
            ),
            anchor: None,
            tag: None,
            flow: true,
        })
    }
}

fn parse_flow(
    source: &str,
    start: usize,
    anchors: &mut HashMap<String, Node>,
) -> Option<(Node, usize)> {
    let mut parser = FlowParser {
        source,
        pos: start,
        anchors,
        depth: 0,
    };
    let node = parser.parse_value()?;
    Some((node, parser.pos))
}

struct Parser<'a> {
    source: &'a str,
    lines: Vec<Line<'a>>,
    index: usize,
    anchors: HashMap<String, Node>,
    errors: bool,
}

impl<'a> Parser<'a> {
    fn skip_blank(&mut self) {
        while self.index < self.lines.len() {
            let line = self.lines[self.index];
            if is_blank(line.text) {
                self.index += 1;
            } else {
                break;
            }
        }
    }

    fn parse_document_root(&mut self) -> Option<Node> {
        while self.index < self.lines.len() {
            let line = self.lines[self.index];
            let trimmed = line.text.trim_start();
            if trimmed.starts_with('%') {
                self.index += 1;
            } else {
                break;
            }
        }
        let node = self.parse_block_node(0)?;
        self.skip_blank();
        if self.index < self.lines.len() {
            let line = self.lines[self.index];
            if !is_blank(line.text) {
                self.errors = true;
            }
        }
        Some(node)
    }

    fn parse_block_node(&mut self, min_indent: usize) -> Option<Node> {
        self.skip_blank();
        let line = *self.lines.get(self.index)?;
        if line.indent < min_indent {
            return None;
        }
        let content = &line.text[line.indent..];
        if content.starts_with('\t') {
            self.errors = true;
        }
        if is_seq_line(content) {
            return self.parse_seq_node(line.indent);
        }
        if find_mapping_colon(content).is_some() {
            return self.parse_map_node(line.indent, None);
        }
        self.index += 1;
        let start = line.start + line.indent;
        self.parse_inline_value(self.index - 1, start, line.indent)
    }

    fn parse_seq_node(&mut self, indent: usize) -> Option<Node> {
        let start_byte = self.lines.get(self.index)?.start + indent;
        let mut items = Vec::new();
        loop {
            self.skip_blank();
            let Some(&line) = self.lines.get(self.index) else {
                break;
            };
            if line.indent != indent {
                break;
            }
            let content = &line.text[indent..];
            if !is_seq_line(content) {
                break;
            }
            let line_idx = self.index;
            let mut item_rel = indent + 1;
            let bytes = line.text.as_bytes();
            while item_rel < bytes.len() && matches!(bytes[item_rel], b' ' | b'\t') {
                item_rel += 1;
            }
            if item_rel >= line.text.len() || line.text[item_rel..].starts_with('#') {
                self.index = line_idx + 1;
                let child = self.parse_block_node(indent + 1);
                items.push(child.unwrap_or_else(|| {
                    null_node(
                        line.start + indent,
                        line.start + line.text.len(),
                        self.source,
                    )
                }));
                continue;
            }
            let item_content = &line.text[item_rel..];
            if find_mapping_colon(item_content).is_some() {
                match self.parse_map_node(item_rel, Some((line_idx, item_rel))) {
                    Some(node) => items.push(node),
                    None => {
                        self.index = line_idx + 1;
                        return None;
                    }
                }
            } else {
                self.index = line_idx + 1;
                let node = self.parse_inline_value(line_idx, line.start + item_rel, indent)?;
                items.push(node);
            }
        }
        let end = items
            .last()
            .map(|item| utf16_offset(self.source, item.range.1.min(self.source.len())))
            .unwrap_or_else(|| utf16_offset(self.source, start_byte));
        Some(Node {
            kind: NodeKind::Seq(items),
            range: (utf16_offset(self.source, start_byte), end),
            anchor: None,
            tag: None,
            flow: false,
        })
    }

    fn parse_map_node(
        &mut self,
        map_indent: usize,
        first_line: Option<(usize, usize)>,
    ) -> Option<Node> {
        let mut pairs = Vec::new();
        let mut pending = first_line;
        let start_byte = match pending {
            Some((line_idx, rel)) => self.lines.get(line_idx)?.start + rel,
            None => self.lines.get(self.index)?.start + map_indent,
        };
        loop {
            let (line_idx, key_rel) = if let Some(value) = pending.take() {
                value
            } else {
                self.skip_blank();
                let Some(&line) = self.lines.get(self.index) else {
                    break;
                };
                if line.indent != map_indent {
                    break;
                }
                let content = &line.text[map_indent..];
                if is_seq_line(content) || find_mapping_colon(content).is_none() {
                    break;
                }
                (self.index, map_indent)
            };
            let line = *self.lines.get(line_idx)?;
            let content = &line.text[key_rel..];
            if content.starts_with('\t') {
                self.errors = true;
            }
            let colon_rel = find_mapping_colon(content)?;
            if content[..colon_rel].encode_utf16().count() > 1024 {
                self.errors = true;
            }
            let key_start = line.start + key_rel;
            let key_limit = key_start + colon_rel;
            let key_scalar_start = key_start;
            let key_scalar_end = self.source[key_scalar_start..key_limit]
                .trim_end_matches([' ', '\t'])
                .len()
                + key_scalar_start;
            let (key_scalar, _, key_valid) =
                parse_scalar_token(self.source, key_scalar_start, key_scalar_end);
            if !key_valid {
                self.errors = true;
            }
            let key_node = Node {
                kind: NodeKind::Scalar(key_scalar),
                range: (
                    utf16_offset(self.source, key_scalar_start),
                    utf16_offset(self.source, key_scalar_end),
                ),
                anchor: None,
                tag: None,
                flow: false,
            };
            let colon_end = key_start + colon_rel + 1;
            let line_end = line.start + line.text.len();
            let mut value_rel = colon_end;
            while value_rel < line_end && matches!(self.source.as_bytes()[value_rel], b' ' | b'\t')
            {
                value_rel += 1;
            }
            let empty_value =
                value_rel >= line_end || self.source[value_rel..line_end].starts_with('#');
            self.index = line_idx + 1;
            let value_node = if empty_value {
                self.parse_block_node(map_indent + 1)
                    .unwrap_or_else(|| null_node(value_rel, value_rel, self.source))
            } else {
                self.parse_inline_value(line_idx, value_rel, map_indent)?
            };
            pairs.push(Pair {
                key: key_node,
                value: value_node,
            });
        }
        if pairs.is_empty() {
            return None;
        }
        let end = pairs
            .last()
            .map(|pair| utf16_offset(self.source, pair.value.range.1.min(self.source.len())))
            .unwrap_or_else(|| utf16_offset(self.source, start_byte));
        Some(Node {
            kind: NodeKind::Map(pairs),
            range: (utf16_offset(self.source, start_byte), end),
            anchor: None,
            tag: None,
            flow: false,
        })
    }

    fn parse_inline_value(
        &mut self,
        line_idx: usize,
        abs_start: usize,
        owner_indent: usize,
    ) -> Option<Node> {
        let line = *self.lines.get(line_idx)?;
        let line_end = line.start + line.text.len();
        let bytes = self.source.as_bytes();
        let mut pos = abs_start;
        let mut anchor: Option<String> = None;
        let mut tag: Option<String> = None;
        loop {
            while pos < line_end && matches!(bytes[pos], b' ' | b'\t') {
                pos += 1;
            }
            if pos < line_end && bytes[pos] == b'&' {
                let name_start = pos + 1;
                let mut end = name_start;
                while end < line_end
                    && !bytes[end].is_ascii_whitespace()
                    && !matches!(bytes[end], b',' | b']' | b'}' | b'[' | b'{')
                {
                    end += 1;
                }
                if end > name_start {
                    anchor = Some(self.source[name_start..end].to_owned());
                    pos = end;
                    continue;
                }
            }
            if pos < line_end && bytes[pos] == b'!' {
                let mut end = pos;
                while end < line_end && !bytes[end].is_ascii_whitespace() {
                    end += 1;
                }
                tag = Some(self.source[pos..end].to_owned());
                pos = end;
                continue;
            }
            break;
        }
        let make = |mut node: Node, anchors: &mut HashMap<String, Node>| -> Node {
            node.anchor = anchor.clone();
            node.tag = tag.clone();
            if let Some(name) = tag.as_deref() {
                apply_scalar_tag(&mut node, name);
            }
            if let Some(name) = anchor.clone() {
                anchors.insert(name, node.clone());
            }
            node
        };
        if pos >= line_end || bytes[pos] == b'#' {
            let nested = if self.index < self.lines.len() {
                self.parse_block_node(owner_indent + 1)
            } else {
                None
            };
            let node = nested.unwrap_or_else(|| null_node(pos, pos, self.source));
            return Some(make(node, &mut self.anchors));
        }
        let first = bytes[pos];
        if (first == b'|' || first == b'>') && {
            let rest = &self.source[pos + 1..line_end];
            rest.chars()
                .take_while(|c| !c.is_whitespace())
                .all(|c| matches!(c, '-' | '+' | '1'..='9'))
        } {
            let indicator = first;
            let start = pos;
            let header = self.source[pos + 1..line_end]
                .chars()
                .take_while(|c| !c.is_whitespace())
                .collect::<String>();
            let mut chomp = ' ';
            let mut explicit_indent = 0usize;
            for character in header.chars() {
                match character {
                    '-' | '+' if chomp == ' ' => chomp = character,
                    '1'..='9' if explicit_indent == 0 => {
                        explicit_indent = character.to_digit(10).unwrap_or(0) as usize;
                    }
                    _ => self.errors = true,
                }
            }
            let line_ends_with_newline = |line: Line<'_>| {
                self.source
                    .as_bytes()
                    .get(line.start + line.text.len())
                    .is_some_and(|byte| *byte == b'\n' || *byte == b'\r')
            };
            let mut block_lines: Vec<(usize, String)> = Vec::new();
            let mut last_terminated = false;
            let mut cursor = line_idx + 1;
            while cursor < self.lines.len() {
                let candidate = self.lines[cursor];
                if candidate.text.trim().is_empty() {
                    block_lines.push((candidate.indent, String::new()));
                    last_terminated = line_ends_with_newline(candidate);
                    cursor += 1;
                    continue;
                }
                if candidate.indent <= owner_indent {
                    break;
                }
                block_lines.push((
                    candidate.indent,
                    candidate.text[candidate.indent..].to_owned(),
                ));
                last_terminated = line_ends_with_newline(candidate);
                cursor += 1;
            }
            let mut lines = block_lines;
            if !lines.is_empty() && last_terminated {
                lines.push((0, String::new()));
            }
            let mut chomp_start = lines.len();
            while chomp_start > 0 {
                if lines[chomp_start - 1].1.is_empty() {
                    chomp_start -= 1;
                } else {
                    break;
                }
            }
            let value = if chomp_start == 0 {
                if chomp == '+' && !lines.is_empty() {
                    "\n".repeat((lines.len() - 1).max(1))
                } else {
                    String::new()
                }
            } else {
                let mut trim_indent = owner_indent + explicit_indent;
                let mut content_start = 0usize;
                for (index, (indent, content)) in lines.iter().enumerate().take(chomp_start) {
                    if content.is_empty() {
                        if explicit_indent == 0 && *indent > trim_indent {
                            trim_indent = *indent;
                        }
                    } else {
                        if *indent < trim_indent {
                            self.errors = true;
                        }
                        if explicit_indent == 0 {
                            trim_indent = *indent;
                        }
                        content_start = index;
                        break;
                    }
                }
                let mut trailing = lines.len();
                while trailing > chomp_start {
                    trailing -= 1;
                    if lines[trailing].0 > trim_indent {
                        chomp_start = trailing + 1;
                    }
                    if trailing < chomp_start {
                        break;
                    }
                }
                let literal = indicator == b'|';
                let mut value = String::new();
                let mut sep = "";
                let mut previous_more = false;
                for (indent, _) in &lines[..content_start] {
                    let extra = indent.saturating_sub(trim_indent);
                    value.push_str(&" ".repeat(extra));
                    value.push('\n');
                }
                for (indent, content) in &lines[content_start..chomp_start] {
                    let extra = indent.saturating_sub(trim_indent);
                    if !content.is_empty() && *indent < trim_indent {
                        self.errors = true;
                    }
                    if literal {
                        value.push_str(sep);
                        value.push_str(&" ".repeat(extra));
                        value.push_str(content);
                        sep = "\n";
                    } else if *indent > trim_indent || content.starts_with('\t') {
                        if sep == " " {
                            sep = "\n";
                        } else if !previous_more && sep == "\n" {
                            sep = "\n\n";
                        }
                        value.push_str(sep);
                        value.push_str(&" ".repeat(extra));
                        value.push_str(content);
                        sep = "\n";
                        previous_more = true;
                    } else if content.is_empty() {
                        if sep == "\n" {
                            value.push('\n');
                        } else {
                            sep = "\n";
                        }
                    } else {
                        value.push_str(sep);
                        value.push_str(content);
                        sep = " ";
                        previous_more = false;
                    }
                }
                match chomp {
                    '-' => {}
                    '+' => {
                        for line in &lines[chomp_start..] {
                            value.push('\n');
                            value.push_str(&" ".repeat(line.0.saturating_sub(trim_indent)));
                        }
                        if !value.ends_with('\n') {
                            value.push('\n');
                        }
                    }
                    _ => value.push('\n'),
                }
                value
            };
            let end_byte = if cursor < self.lines.len() {
                self.lines[cursor].start
            } else {
                self.source.len()
            };
            self.index = cursor;
            let node = Node {
                kind: NodeKind::Scalar(Scalar {
                    value: ScalarValue::String(value),
                    source: None,
                    scalar_type: if indicator == b'|' {
                        ScalarType::BlockLiteral
                    } else {
                        ScalarType::BlockFolded
                    },
                }),
                range: (
                    utf16_offset(self.source, start),
                    utf16_offset(self.source, end_byte),
                ),
                anchor: None,
                tag: None,
                flow: false,
            };
            return Some(make(node, &mut self.anchors));
        }
        if first == b'*' {
            let start = pos;
            pos += 1;
            let name_start = pos;
            while pos < line_end
                && !bytes[pos].is_ascii_whitespace()
                && !matches!(bytes[pos], b',' | b']' | b'}')
            {
                pos += 1;
            }
            let name = self.source[name_start..pos].to_owned();
            let node = Node {
                kind: NodeKind::Alias(name),
                range: (
                    utf16_offset(self.source, start),
                    utf16_offset(self.source, pos),
                ),
                anchor: None,
                tag: None,
                flow: false,
            };
            self.index = line_idx + 1;
            return Some(make(node, &mut self.anchors));
        }
        if first == b'[' || first == b'{' {
            let start = pos;
            let node = match parse_flow(self.source, start, &mut self.anchors) {
                Some((mut node, end)) => {
                    let newlines = self.source[start..end].matches('\n').count();
                    self.index = line_idx + 1 + newlines;
                    node.flow = true;
                    node
                }
                None => {
                    self.errors = true;
                    self.index = line_idx + 1;
                    let fallback = if first == b'[' {
                        NodeKind::Seq(Vec::new())
                    } else {
                        NodeKind::Map(Vec::new())
                    };
                    Node {
                        kind: fallback,
                        range: (
                            utf16_offset(self.source, start),
                            utf16_offset(self.source, line_end),
                        ),
                        anchor: None,
                        tag: None,
                        flow: true,
                    }
                }
            };
            return Some(make(node, &mut self.anchors));
        }
        if first == b'"' || first == b'\'' {
            let (scalar, end, valid) = parse_scalar_token(self.source, pos, self.source.len());
            if !valid {
                self.errors = true;
            }
            let newlines = self.source[pos..end.min(self.source.len())]
                .matches('\n')
                .count();
            self.index = line_idx + 1 + newlines;
            let node = Node {
                kind: NodeKind::Scalar(scalar),
                range: (
                    utf16_offset(self.source, pos),
                    utf16_offset(self.source, end),
                ),
                anchor: None,
                tag: None,
                flow: false,
            };
            return Some(make(node, &mut self.anchors));
        }
        let (scalar, end, _) = parse_scalar_token(self.source, pos, line_end);
        self.index = line_idx + 1;
        let node = Node {
            kind: NodeKind::Scalar(scalar),
            range: (
                utf16_offset(self.source, pos),
                utf16_offset(self.source, end),
            ),
            anchor: None,
            tag: None,
            flow: false,
        };
        Some(make(node, &mut self.anchors))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ResolvedKey {
    String(String),
    Number(u64),
    Bool(bool),
    Null,
}

fn resolved_key(node: &Node) -> Option<ResolvedKey> {
    let scalar = node.scalar()?;
    Some(match &scalar.value {
        ScalarValue::String(text) => ResolvedKey::String(text.clone()),
        ScalarValue::Number(number) => ResolvedKey::Number(if number.is_nan() {
            f64::NAN.to_bits()
        } else if *number == 0.0 {
            0
        } else {
            number.to_bits()
        }),
        ScalarValue::Bool(value) => ResolvedKey::Bool(*value),
        ScalarValue::Null => ResolvedKey::Null,
    })
}

fn has_duplicate_keys(node: &Node) -> bool {
    match &node.kind {
        NodeKind::Scalar(_) | NodeKind::Alias(_) => false,
        NodeKind::Seq(items) => items.iter().any(has_duplicate_keys),
        NodeKind::Map(pairs) => {
            let mut seen = HashSet::new();
            for pair in pairs {
                if let Some(key) = resolved_key(&pair.key)
                    && !seen.insert(key)
                {
                    return true;
                }
                if has_duplicate_keys(&pair.key) || has_duplicate_keys(&pair.value) {
                    return true;
                }
            }
            false
        }
    }
}

fn parse_segment<'a>(source: &'a str, lines: Vec<Line<'a>>) -> Document {
    if lines.iter().all(|line| is_blank(line.text)) {
        return Document {
            contents: None,
            anchors: HashMap::new(),
            errors: false,
        };
    }
    let inline_block_error = lines.first().is_some_and(|line| {
        line.document_start_content
            && (is_seq_line(line.text) || find_mapping_colon(line.text).is_some())
    });
    let mut parser = Parser {
        source,
        lines,
        index: 0,
        anchors: HashMap::new(),
        errors: false,
    };
    let contents = parser.parse_document_root();
    if inline_block_error || contents.as_ref().is_some_and(has_duplicate_keys) {
        parser.errors = true;
    }
    Document {
        contents,
        anchors: parser.anchors,
        errors: parser.errors,
    }
}

pub fn parse_all_documents(contents: &str) -> Vec<Document> {
    let lines = make_lines(contents);
    let mut segments: Vec<Vec<Line<'_>>> = Vec::new();
    let mut current: Vec<Line<'_>> = Vec::new();
    let mut explicit_start = false;
    let mut after_document_end = false;
    for mut line in lines {
        if after_document_end && let Some(text) = line.text.strip_prefix('\u{feff}') {
            line.start += '\u{feff}'.len_utf8();
            line.text = text;
            line.indent = text.bytes().take_while(|byte| *byte == b' ').count();
        }
        if line.indent == 0 && is_document_start(line.text) {
            if explicit_start || current.iter().any(|item| !is_blank(item.text)) {
                segments.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
            explicit_start = true;
            after_document_end = false;
            let rest = &line.text[3..];
            let content = rest.trim_start_matches([' ', '\t']);
            if !content.is_empty() && !content.starts_with('#') {
                let skipped = rest.len() - content.len();
                current.push(Line {
                    start: line.start + 3 + skipped,
                    text: content,
                    indent: 0,
                    document_start_content: true,
                });
            }
            continue;
        }
        if line.indent == 0 && is_document_end(line.text) {
            if explicit_start || current.iter().any(|item| !is_blank(item.text)) {
                segments.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
            explicit_start = false;
            after_document_end = true;
            continue;
        }
        if !is_blank(line.text) {
            after_document_end = false;
        }
        current.push(line);
    }
    if explicit_start || current.iter().any(|item| !is_blank(item.text)) {
        segments.push(current);
    }
    if segments.is_empty() && !contents.trim().is_empty() {
        segments.push(Vec::new());
    }
    segments
        .into_iter()
        .map(|segment| parse_segment(contents, segment))
        .collect()
}

pub fn parse_document(contents: &str) -> Document {
    let mut documents = parse_all_documents(contents);
    let multiple = documents.len() > 1;
    match documents.first_mut() {
        Some(first) => {
            if multiple {
                first.errors = true;
            }
            first.clone()
        }
        None => Document {
            contents: None,
            anchors: HashMap::new(),
            errors: false,
        },
    }
}
