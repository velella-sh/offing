//! Port of the `yaml` package stringifier for Kubernetes label maps.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FoldMode {
    Flow,
    Block,
    Quoted,
}

#[derive(Clone, Debug)]
struct Ctx {
    implicit_key: bool,
    in_flow: bool,
    indent: Vec<u16>,
    indent_at_start: Option<usize>,
    force_block_indent: bool,
}

impl Ctx {
    fn new(
        implicit_key: bool,
        in_flow: bool,
        indent: &str,
        indent_at_start: Option<usize>,
    ) -> Self {
        Self {
            implicit_key,
            in_flow,
            indent: indent.encode_utf16().collect(),
            indent_at_start,
            force_block_indent: false,
        }
    }
}

static PLAIN_UNSAFE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^[\n\t ,\[\]{}#&*!|>'"%@`]|^[?-]$|^[?-][ \t]|[\n:][ \t]|[ \t]\n|[\n\t ]#|[\n\t :]$"#,
    )
    .expect("yaml plain pattern")
});

static SCHEMA_TESTS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"^(?:~|[Nn]ull|NULL)?$",
        r"^(?:[Tt]rue|TRUE|[Ff]alse|FALSE)$",
        r"^0o[0-7]+$",
        r"^[-+]?[0-9]+$",
        r"^0x[0-9a-fA-F]+$",
        r"^(?:[-+]?\.(?:inf|Inf|INF)|\.nan|\.NaN|\.NAN)$",
        r"^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)[eE][-+]?[0-9]+$",
        r"^[-+]?(?:\.[0-9]+|[0-9]+\.[0-9]*)$",
    ]
    .into_iter()
    .map(|pattern| Regex::new(pattern).expect("yaml schema pattern"))
    .collect()
});

pub fn stringify_string(
    value: &str,
    implicit_key: bool,
    in_flow: bool,
    indent: &str,
    indent_at_start: Option<usize>,
) -> String {
    let units: Vec<u16> = value.encode_utf16().collect();
    let ctx = Ctx::new(implicit_key, in_flow, indent, indent_at_start);
    if has_control_or_unpaired_surrogate(&units) {
        return from_units(&double_quoted_string(&units, &ctx));
    }
    let rendered = plain_string(&units, &ctx);
    from_units(&rendered)
}

fn has_control_or_unpaired_surrogate(units: &[u16]) -> bool {
    let mut index = 0usize;
    while index < units.len() {
        let unit = units[index];
        let scalar = unit as u32;
        if (0xd800..=0xdbff).contains(&scalar) {
            if let Some(next) = units.get(index + 1)
                && (0xdc00..=0xdfff).contains(&(*next as u32))
            {
                index += 2;
                continue;
            }
            return true;
        }
        if (0xdc00..=0xdfff).contains(&scalar)
            || matches!(scalar, 0x00..=0x08 | 0x0b..=0x1f | 0x7f..=0x9f)
        {
            return true;
        }
        index += 1;
    }
    false
}

fn from_units(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn at(text: &[u16], index: isize) -> Option<u16> {
    usize::try_from(index)
        .ok()
        .and_then(|index| text.get(index).copied())
}

fn slice(text: &[u16], start: isize, end: isize) -> Vec<u16> {
    let len = text.len() as isize;
    let norm = |index: isize| {
        if index < 0 {
            (len + index).max(0) as usize
        } else {
            index.min(len) as usize
        }
    };
    let start = norm(start);
    let end = norm(end);
    if start >= end {
        return Vec::new();
    }
    text[start..end].to_vec()
}

fn contains_document_marker(units: &[u16]) -> bool {
    let mut line_start = true;
    for (index, unit) in units.iter().enumerate() {
        if line_start
            && (*unit == b'%' as u16
                || units[index..].starts_with(&[b'-' as u16, b'-' as u16, b'-' as u16])
                || units[index..].starts_with(&[b'.' as u16, b'.' as u16, b'.' as u16]))
        {
            return true;
        }
        line_start = *unit == b'\n' as u16;
    }
    false
}

fn json_stringify(input: &[u16]) -> Vec<u16> {
    let mut out = vec![b'"' as u16];
    let mut index = 0usize;
    while index < input.len() {
        let unit = input[index];
        let scalar = unit as u32;
        match scalar {
            0x22 => out.extend(units("\\\"")),
            0x5c => out.extend(units("\\\\")),
            0x08 => out.extend(units("\\b")),
            0x09 => out.extend(units("\\t")),
            0x0a => out.extend(units("\\n")),
            0x0c => out.extend(units("\\f")),
            0x0d => out.extend(units("\\r")),
            0x00..=0x1f => out.extend(units(&format!("\\u{scalar:04x}"))),
            0xd800..=0xdbff => {
                if let Some(next) = input.get(index + 1)
                    && (0xdc00..=0xdfff).contains(&(*next as u32))
                {
                    out.push(unit);
                    out.push(*next);
                    index += 2;
                    continue;
                }
                out.extend(units(&format!("\\u{scalar:04x}")));
            }
            0xdc00..=0xdfff => out.extend(units(&format!("\\u{scalar:04x}"))),
            _ => out.push(unit),
        }
        index += 1;
    }
    out.push(b'"' as u16);
    out
}

fn double_quoted_string(value: &[u16], ctx: &Ctx) -> Vec<u16> {
    let json = json_stringify(value);
    let indent = if !ctx.indent.is_empty() {
        ctx.indent.clone()
    } else if contains_document_marker(value) {
        units("  ")
    } else {
        Vec::new()
    };
    let len = json.len();
    let min_multi_line = 40usize;
    let mut out: Vec<u16> = Vec::new();
    let mut start = 0usize;
    let mut index: isize = 0;
    while let Some(mut ch) = at(&json, index) {
        if ch == b' ' as u16
            && at(&json, index + 1) == Some(b'\\' as u16)
            && at(&json, index + 2) == Some(b'n' as u16)
        {
            out.extend_from_slice(&slice(&json, start as isize, index));
            out.extend(units("\\ "));
            index += 1;
            start = index as usize;
            ch = b'\\' as u16;
        }
        if ch == b'\\' as u16 {
            match at(&json, index + 1) {
                Some(next) if next == b'u' as u16 => {
                    out.extend_from_slice(&slice(&json, start as isize, index));
                    let code: String = from_units(&slice(&json, index + 2, index + 6));
                    match code.as_str() {
                        "0000" => out.extend(units("\\0")),
                        "0007" => out.extend(units("\\a")),
                        "000b" => out.extend(units("\\v")),
                        "001b" => out.extend(units("\\e")),
                        "0085" => out.extend(units("\\N")),
                        "00a0" => out.extend(units("\\_")),
                        "2028" => out.extend(units("\\L")),
                        "2029" => out.extend(units("\\P")),
                        _ if code.starts_with("00") => {
                            out.extend(units("\\x"));
                            out.extend(units(&code[2..]));
                        }
                        _ => out.extend_from_slice(&slice(&json, index, index + 6)),
                    }
                    index += 5;
                    start = (index + 1) as usize;
                }
                Some(next) if next == b'n' as u16 => {
                    if ctx.implicit_key
                        || at(&json, index + 2) == Some(b'"' as u16)
                        || len < min_multi_line
                    {
                        index += 1;
                    } else {
                        out.extend_from_slice(&slice(&json, start as isize, index));
                        out.extend(units("\n\n"));
                        while at(&json, index + 2) == Some(b'\\' as u16)
                            && at(&json, index + 3) == Some(b'n' as u16)
                            && at(&json, index + 4) != Some(b'"' as u16)
                        {
                            out.push(b'\n' as u16);
                            index += 2;
                        }
                        out.extend_from_slice(&indent);
                        if at(&json, index + 2) == Some(b' ' as u16) {
                            out.push(b'\\' as u16);
                        }
                        index += 1;
                        start = (index + 1) as usize;
                    }
                }
                _ => index += 1,
            }
        }
        index += 1;
    }
    let result = if start != 0 {
        let mut combined = out;
        combined.extend_from_slice(&slice(&json, start as isize, len as isize));
        combined
    } else {
        json
    };
    if ctx.implicit_key {
        result
    } else {
        fold_flow_lines(&result, &indent, FoldMode::Quoted, ctx.indent_at_start).0
    }
}

fn single_quoted_string(value: &[u16], ctx: &Ctx) -> Vec<u16> {
    let has_space_newline = value.windows(2).any(|pair| {
        (matches!(pair[0], 0x20 | 0x09) && pair[1] == 0x0a)
            || (pair[0] == 0x0a && matches!(pair[1], 0x20 | 0x09))
    });
    if (ctx.implicit_key && value.contains(&(b'\n' as u16))) || has_space_newline {
        return double_quoted_string(value, ctx);
    }
    let indent = if !ctx.indent.is_empty() {
        ctx.indent.clone()
    } else if contains_document_marker(value) {
        units("  ")
    } else {
        Vec::new()
    };
    let mut res = vec![b'\'' as u16];
    for unit in value {
        if *unit == b'\'' as u16 {
            res.extend_from_slice(&[b'\'' as u16, b'\'' as u16]);
        } else {
            res.push(*unit);
        }
    }
    res = append_newlines_and_indent(&res, &indent);
    res.push(b'\'' as u16);
    if ctx.implicit_key {
        res
    } else {
        fold_flow_lines(&res, &indent, FoldMode::Flow, ctx.indent_at_start).0
    }
}

fn quoted_string(value: &[u16], ctx: &Ctx) -> Vec<u16> {
    let has_double = value.contains(&(b'"' as u16));
    let has_single = value.contains(&(b'\'' as u16));
    if has_double && !has_single {
        single_quoted_string(value, ctx)
    } else {
        double_quoted_string(value, ctx)
    }
}

fn line_length_over_limit(value: &[u16], line_width: isize, indent_length: usize) -> bool {
    if line_width <= 0 {
        return false;
    }
    let limit = line_width - indent_length as isize;
    let len = value.len() as isize;
    if len <= limit {
        return false;
    }
    let mut start = 0isize;
    for i in 0..len {
        if value[i as usize] == b'\n' as u16 {
            if i - start > limit {
                return true;
            }
            start = i + 1;
            if len - start <= limit {
                return false;
            }
        }
    }
    true
}

/// `value.replace(/\n+/g, `$&${indent}`)`
fn append_indent_after_newline_runs(value: &[u16], indent: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(value.len());
    let mut index = 0usize;
    while index < value.len() {
        if value[index] == b'\n' as u16 {
            let start = index;
            while index < value.len() && value[index] == b'\n' as u16 {
                index += 1;
            }
            out.extend_from_slice(&value[start..index]);
            out.extend_from_slice(indent);
        } else {
            out.push(value[index]);
            index += 1;
        }
    }
    out
}

/// `value.replace(/\n+/g, `$&\n${indent}`)`
fn append_newlines_and_indent(value: &[u16], indent: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(value.len());
    let mut index = 0usize;
    while index < value.len() {
        if value[index] == b'\n' as u16 {
            let start = index;
            while index < value.len() && value[index] == b'\n' as u16 {
                index += 1;
            }
            out.extend_from_slice(&value[start..index]);
            out.push(b'\n' as u16);
            out.extend_from_slice(indent);
        } else {
            out.push(value[index]);
            index += 1;
        }
    }
    out
}

/// `end.replace(blockEndNewlines, `$&${indent}`)` where blockEndNewlines matches
/// every newline run that is followed by another character.
fn append_indent_after_internal_newline_runs(value: &[u16], indent: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(value.len());
    let mut index = 0usize;
    while index < value.len() {
        if value[index] == b'\n' as u16 {
            let start = index;
            while index < value.len() && value[index] == b'\n' as u16 {
                index += 1;
            }
            out.extend_from_slice(&value[start..index]);
            if index < value.len() {
                out.extend_from_slice(indent);
            }
        } else {
            out.push(value[index]);
            index += 1;
        }
    }
    out
}

/// `value.replace(/\n+/g, '\n$&')`
fn prepend_newline_to_runs(value: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < value.len() {
        if value[index] == b'\n' as u16 {
            out.push(b'\n' as u16);
            while index < value.len() && value[index] == b'\n' as u16 {
                out.push(value[index]);
                index += 1;
            }
        } else {
            out.push(value[index]);
            index += 1;
        }
    }
    out
}

fn is_js_line_terminator(unit: u16) -> bool {
    matches!(unit as u32, 0x0a | 0x0d | 0x2028 | 0x2029)
}

/// `value.replace(/(?:^|\n)([\t ].*)(?:([\n\t ]*)\n(?![\n\t ]))?/g, '$1$2')`
fn strip_folded_indent(value: &[u16]) -> Vec<u16> {
    let len = value.len();
    let mut out = Vec::new();
    let mut search = 0usize;
    while search <= len {
        let mut found: Option<(usize, usize, usize, usize)> = None;
        for start in search..=len {
            let content_start = if start == 0 {
                if at(value, 0) == Some(b' ' as u16) || at(value, 0) == Some(b'\t' as u16) {
                    0usize
                } else if at(value, 0) == Some(b'\n' as u16)
                    && (at(value, 1) == Some(b' ' as u16) || at(value, 1) == Some(b'\t' as u16))
                {
                    1usize
                } else {
                    continue;
                }
            } else if at(value, start as isize) == Some(b'\n' as u16) {
                if at(value, start as isize + 1) == Some(b' ' as u16)
                    || at(value, start as isize + 1) == Some(b'\t' as u16)
                {
                    start + 1
                } else {
                    continue;
                }
            } else {
                continue;
            };
            let line_end = (content_start..len)
                .find(|index| is_js_line_terminator(value[*index]))
                .unwrap_or(len);
            let allowed = |unit: u16| matches!(unit as u32, 0x20 | 0x09 | 0x0a);
            let mut allowed_end = line_end;
            while allowed_end < len && allowed(value[allowed_end]) {
                allowed_end += 1;
            }
            let mut group2: Option<usize> = None;
            if allowed_end > line_end {
                let mut p = allowed_end - 1;
                loop {
                    if p < line_end {
                        break;
                    }
                    let next = at(value, p as isize + 1);
                    if value[p] == b'\n' as u16
                        && !next.is_some_and(|unit| matches!(unit as u32, 0x20 | 0x09 | 0x0a))
                    {
                        group2 = Some(p);
                        break;
                    }
                    if p == line_end {
                        break;
                    }
                    p -= 1;
                }
            }
            let (replacement_end, match_end) = match group2 {
                Some(position) => (position, position + 1),
                None => (line_end, line_end),
            };
            found = Some((start, content_start, replacement_end, match_end));
            break;
        }
        let Some((match_start, content_start, replacement_end, match_end)) = found else {
            out.extend_from_slice(&value[search.min(len)..]);
            break;
        };
        out.extend_from_slice(&value[search..match_start]);
        out.extend_from_slice(&value[content_start..replacement_end]);
        if match_end <= search {
            search = match_end + 1;
        } else {
            search = match_end;
        }
    }
    out
}

fn block_string(value: &[u16], ctx: &Ctx) -> Vec<u16> {
    if ends_with_newline_whitespace(value) {
        return quoted_string(value, ctx);
    }
    let indent = if !ctx.indent.is_empty() {
        ctx.indent.clone()
    } else if ctx.force_block_indent || contains_document_marker(value) {
        units("  ")
    } else {
        Vec::new()
    };
    let literal = !line_length_over_limit(value, 80, indent.len());
    if value.is_empty() {
        return units(if literal { "|\n" } else { ">\n" });
    }
    let mut end_start = value.len();
    while end_start > 0 {
        let ch = value[end_start - 1];
        if ch != b'\n' as u16 && ch != b'\t' as u16 && ch != b' ' as u16 {
            break;
        }
        end_start -= 1;
    }
    let mut end = value[end_start..].to_vec();
    let end_nl_pos = end.iter().position(|unit| *unit == b'\n' as u16);
    let chomp = match end_nl_pos {
        None => "-",
        Some(position) if end_start == 0 || position != end.len() - 1 => "+",
        Some(_) => "",
    };
    if !end.is_empty() {
        let mut trimmed = value[..end_start].to_vec();
        if end.last() == Some(&(b'\n' as u16)) {
            end.pop();
        }
        end = append_indent_after_internal_newline_runs(&end, &indent);
        return finish_block_string(&mut trimmed, &end, &indent, literal, chomp, ctx);
    }
    let mut body = value.to_vec();
    finish_block_string(&mut body, &end, &indent, literal, chomp, ctx)
}

fn ends_with_newline_whitespace(value: &[u16]) -> bool {
    if value.len() < 2 {
        return false;
    }
    let mut index = value.len();
    while index > 0 && matches!(value[index - 1] as u32, 0x20 | 0x09) {
        index -= 1;
    }
    index > 0 && value[index - 1] == b'\n' as u16 && index < value.len()
}

fn finish_block_string(
    value: &mut Vec<u16>,
    end: &[u16],
    indent: &[u16],
    literal: bool,
    chomp: &str,
    ctx: &Ctx,
) -> Vec<u16> {
    let mut start_with_space = false;
    let mut start_nl_pos: Option<usize> = None;
    let mut start_end = 0usize;
    while start_end < value.len() {
        let ch = value[start_end];
        if ch == b' ' as u16 {
            start_with_space = true;
        } else if ch == b'\n' as u16 {
            start_nl_pos = Some(start_end);
        } else {
            break;
        }
        start_end += 1;
    }
    let start_len = match start_nl_pos {
        Some(position) if position < start_end => position + 1,
        _ => start_end,
    };
    let mut start = value[..start_len].to_vec();
    if !start.is_empty() {
        *value = value[start_len..].to_vec();
        start = append_indent_after_newline_runs(&start, indent);
    }
    let indent_size = if indent.is_empty() { "1" } else { "2" };
    let header = format!(
        "{}{}",
        if start_with_space { indent_size } else { "" },
        chomp
    );
    if !literal {
        let first = prepend_newline_to_runs(value);
        let second = strip_folded_indent(&first);
        let folded_value = append_indent_after_newline_runs(&second, indent);
        let mut joined = start.clone();
        joined.extend_from_slice(&folded_value);
        joined.extend_from_slice(end);
        let (body, overflow) =
            fold_flow_lines(&joined, indent, FoldMode::Block, Some(indent.len()));
        if !overflow {
            let mut out = format!(">{header}\n").encode_utf16().collect::<Vec<_>>();
            out.extend_from_slice(indent);
            out.extend_from_slice(&body);
            return out;
        }
    }
    let expanded = append_indent_after_newline_runs(value, indent);
    let mut out = format!("|{header}\n").encode_utf16().collect::<Vec<_>>();
    out.extend_from_slice(indent);
    out.extend_from_slice(&start);
    out.extend_from_slice(&expanded);
    out.extend_from_slice(end);
    let _ = ctx;
    out
}

fn plain_string(value: &[u16], ctx: &Ctx) -> Vec<u16> {
    let value_string = from_units(value);
    if (ctx.implicit_key && value.contains(&(b'\n' as u16)))
        || (ctx.in_flow
            && value
                .iter()
                .any(|unit| matches!(*unit as u32, 0x5b | 0x5d | 0x7b | 0x7d | 0x2c)))
    {
        return quoted_string(value, ctx);
    }
    if PLAIN_UNSAFE.is_match(&value_string) {
        return if ctx.implicit_key || ctx.in_flow || !value.contains(&(b'\n' as u16)) {
            quoted_string(value, ctx)
        } else {
            block_string(value, ctx)
        };
    }
    if !ctx.implicit_key && !ctx.in_flow && value.contains(&(b'\n' as u16)) {
        return block_string(value, ctx);
    }
    if contains_document_marker(value) {
        if ctx.indent.is_empty() {
            let mut forced = ctx.clone();
            forced.force_block_indent = true;
            return block_string(value, &forced);
        }
        if ctx.implicit_key && ctx.indent == units("  ") {
            return quoted_string(value, ctx);
        }
    }
    let str_units = append_newlines_and_indent(value, &ctx.indent);
    let rendered = from_units(&str_units);
    if SCHEMA_TESTS
        .iter()
        .any(|pattern| pattern.is_match(&rendered))
    {
        return quoted_string(value, ctx);
    }
    if ctx.implicit_key {
        str_units
    } else {
        fold_flow_lines(&str_units, &ctx.indent, FoldMode::Flow, ctx.indent_at_start).0
    }
}

fn consume_more_indented_lines(text: &[u16], mut index: isize, indent: isize) -> isize {
    let mut end = index;
    let mut start = index + 1;
    let mut ch = at(text, start);
    while ch == Some(b' ' as u16) || ch == Some(b'\t' as u16) {
        if index < start + indent {
            index += 1;
            ch = at(text, index);
        } else {
            loop {
                index += 1;
                ch = at(text, index);
                if ch.is_none() || ch == Some(b'\n' as u16) {
                    break;
                }
            }
            end = index;
            start = index + 1;
            ch = at(text, start);
        }
    }
    end
}

fn fold_flow_lines(
    text: &[u16],
    indent: &[u16],
    mode: FoldMode,
    indent_at_start: Option<usize>,
) -> (Vec<u16>, bool) {
    let line_width: isize = 80;
    let min_content_width: isize = 20;
    let indent_len = indent.len() as isize;
    let end_step = (1 + min_content_width).max(1 + line_width - indent_len);
    if text.len() as isize <= end_step {
        return (text.to_vec(), false);
    }
    let mut folds: Vec<isize> = Vec::new();
    let mut escaped_folds: HashSet<isize> = HashSet::new();
    let mut end = line_width - indent_len;
    if let Some(prefix) = indent_at_start {
        let prefix = prefix as isize;
        if prefix > line_width - 2isize.max(min_content_width) {
            folds.push(0);
        } else {
            end = line_width - prefix;
        }
    }
    let mut split: Option<isize> = None;
    let mut prev: Option<u16> = None;
    let mut overflow = false;
    let mut index: isize = -1;
    let mut esc_start: isize = -1;
    let mut esc_end: isize = -1;
    if mode == FoldMode::Block {
        index = consume_more_indented_lines(text, index, indent_len);
        if index != -1 {
            end = index + end_step;
        }
    }
    loop {
        index += 1;
        let Some(initial_ch) = at(text, index) else {
            break;
        };
        let mut ch = Some(initial_ch);
        if mode == FoldMode::Quoted && initial_ch == b'\\' as u16 {
            esc_start = index;
            match at(text, index + 1) {
                Some(next) if next == b'x' as u16 => index += 3,
                Some(next) if next == b'u' as u16 => index += 5,
                Some(next) if next == b'U' as u16 => index += 9,
                _ => index += 1,
            }
            esc_end = index;
        }
        if initial_ch == b'\n' as u16 {
            if mode == FoldMode::Block {
                index = consume_more_indented_lines(text, index, indent_len);
            }
            end = index + indent_len + end_step;
            split = None;
        } else {
            if initial_ch == b' ' as u16
                && prev.is_some_and(|value| {
                    value != b' ' as u16 && value != b'\n' as u16 && value != b'\t' as u16
                })
                && let Some(next) = at(text, index + 1)
                && next != b' ' as u16
                && next != b'\n' as u16
                && next != b'\t' as u16
            {
                split = Some(index);
            }
            if index >= end {
                if let Some(at_index) = split.filter(|value| *value != 0) {
                    folds.push(at_index);
                    end = at_index + end_step;
                    split = None;
                } else if mode == FoldMode::Quoted {
                    while prev == Some(b' ' as u16) || prev == Some(b'\t' as u16) {
                        prev = ch;
                        index += 1;
                        ch = at(text, index);
                        overflow = true;
                    }
                    let j = if index > esc_end + 1 {
                        index - 2
                    } else {
                        esc_start - 1
                    };
                    if escaped_folds.contains(&j) {
                        return (text.to_vec(), false);
                    }
                    folds.push(j);
                    escaped_folds.insert(j);
                    end = j + end_step;
                    split = None;
                } else {
                    overflow = true;
                }
            }
        }
        prev = ch;
    }
    if folds.is_empty() {
        return (text.to_vec(), overflow);
    }
    let mut res = slice(text, 0, folds[0]);
    for (fold_index, fold) in folds.iter().enumerate() {
        let end_index = folds
            .get(fold_index + 1)
            .copied()
            .unwrap_or(text.len() as isize);
        if *fold == 0 {
            let mut replaced = units(&format!("\n{}", from_units(indent)));
            replaced.extend_from_slice(&slice(text, 0, end_index));
            res = replaced;
        } else {
            if mode == FoldMode::Quoted && escaped_folds.contains(fold) {
                if let Some(unit) = at(text, *fold) {
                    res.push(unit);
                }
                res.push(b'\\' as u16);
            }
            res.extend(units(&format!("\n{}", from_units(indent))));
            res.extend_from_slice(&slice(text, fold + 1, end_index));
        }
    }
    (res, overflow)
}
