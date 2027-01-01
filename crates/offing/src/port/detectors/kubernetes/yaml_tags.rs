//! YAML tag handling for the package-local infrastructure YAML subset.
//!
//! The shared YAML parser does not parse tags.  This pass tokenizes tags at
//! node starts, removes them from the text while recording the rewritten byte
//! offsets of their values, then applies the tag semantics to the parsed scalar
//! nodes.  Custom tags and `!!str` produce ordinary string scalars;
//! `scalar_tag` exposes the normalized tag so parsers that reject custom tags
//! can match the JavaScript `yaml` library.

use crate::port::detectors::github_actions_matrix::{
    Document, MapEntry, Node, NodeKind, Scalar, ScalarValue,
};
use crate::port::required::js_trim;

const TAG_SENTINEL: &str = "\u{e001}";

#[derive(Clone, Debug)]
pub(super) struct TagSite {
    target: usize,
    tag: String,
}

/// The normalized tag attached to a scalar node, or `None` for an untagged scalar.
pub fn scalar_tag(node: &Node) -> Option<&str> {
    let scalar = node.scalar()?;
    scalar
        .source
        .as_deref()
        .and_then(|source| source.strip_prefix(TAG_SENTINEL))
}

fn normalize_tag(token: &str) -> String {
    if let Some(inner) = token
        .strip_prefix("!<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return inner.to_owned();
    }
    if let Some(rest) = token.strip_prefix("!!") {
        return format!("tag:yaml.org,2002:{rest}");
    }
    token.to_owned()
}

fn tag_token(line: &str, start: usize) -> Option<usize> {
    let bytes = line.as_bytes();
    if bytes.get(start) != Some(&b'!') {
        return None;
    }
    if line[start..].starts_with("!<") {
        let end = line[start + 2..].find('>')? + start + 3;
        return Some(end);
    }
    let mut index = start + 1;
    while index < bytes.len() {
        let character = line[index..].chars().next()?;
        if character.is_whitespace() || matches!(character, ',' | '[' | ']' | '{' | '}') {
            break;
        }
        index += character.len_utf8();
    }
    Some(index)
}

fn leading_spaces(line: &str) -> usize {
    line.bytes().take_while(|byte| *byte == b' ').count()
}

fn line_bounds(text: &str) -> Vec<(usize, usize, usize)> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    while start < text.len() {
        let end = text[start..]
            .find('\n')
            .map(|offset| start + offset)
            .unwrap_or(text.len());
        let next = if end < text.len() { end + 1 } else { end };
        lines.push((start, end, next));
        start = next;
    }
    lines
}

fn next_content_line(lines: &[(usize, usize, usize)], text: &str, current: usize) -> Option<usize> {
    for line in lines.iter().skip(current + 1) {
        let content = &text[line.0..line.1];
        let trimmed = content.trim_matches([' ', '\t', '\r']);
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        return Some(leading_spaces(content));
    }
    None
}

fn is_mapping_colon(line: &str, index: usize) -> bool {
    let next = line[index + 1..].chars().next();
    next.is_none_or(|character| character.is_whitespace())
}

fn line_comment(line: &str, index: usize) -> bool {
    line[index..].starts_with('#')
        && (index == 0
            || line[..index]
                .chars()
                .next_back()
                .is_some_and(char::is_whitespace))
}

/// Strip tags from `text`, returning the rewritten text and tag placements.
pub(super) fn preprocess_tags(text: &str) -> Result<(String, Vec<TagSite>), ()> {
    let lines = line_bounds(text);
    let mut out = String::with_capacity(text.len());
    let mut sites = Vec::new();
    let mut block_parent: Option<usize> = None;
    let mut plain_parent: Option<usize> = None;
    let mut quote: Option<char> = None;

    for (line_index, &(start, end, next)) in lines.iter().enumerate() {
        let original = &text[start..end];
        let newline = &text[end..next];
        if let Some(parent) = block_parent {
            let trimmed = original.trim_matches([' ', '\t', '\r']);
            if trimmed.is_empty() || trimmed.starts_with('#') || leading_spaces(original) > parent {
                out.push_str(original);
                out.push_str(newline);
                continue;
            }
            block_parent = None;
        }
        if let Some(parent) = plain_parent {
            let trimmed = original.trim_matches([' ', '\t', '\r']);
            if trimmed.is_empty() || trimmed.starts_with('#') {
                out.push_str(original);
                out.push_str(newline);
                continue;
            }
            if leading_spaces(original) > parent {
                out.push_str(original);
                out.push_str(newline);
                continue;
            }
            plain_parent = None;
        }

        let line_out_start = out.len();
        let mut index = 0usize;
        let mut in_quote = quote.take();
        let mut in_plain = false;
        let mut node_col: Option<usize> = None;
        let mut plain_parent_col = leading_spaces(original);
        // `in_plain` only becomes meaningful after the first scalar character;
        // otherwise the line starts at a node boundary.
        let mut at_node_start = in_quote.is_none();
        if in_quote.is_some() {
            at_node_start = false;
        }
        let mut seen_tag = false;
        let mut flow_depth = 0usize;
        let mut opens_block = false;
        let mut plain_ends_line = false;
        let mut comment_seen = false;

        while index < original.len() {
            let character = original[index..].chars().next().ok_or(())?;
            if let Some(active) = in_quote {
                if active == '"' && character == '\\' {
                    out.push(character);
                    let escaped_start = index + character.len_utf8();
                    if escaped_start >= original.len() {
                        break;
                    }
                    let escaped = original[escaped_start..].chars().next().ok_or(())?;
                    out.push(escaped);
                    index = escaped_start + escaped.len_utf8();
                    continue;
                }
                out.push(character);
                index += character.len_utf8();
                if active == '\'' && character == '\'' {
                    if original[index..].starts_with('\'') {
                        out.push('\'');
                        index += 1;
                        continue;
                    }
                    in_quote = None;
                    at_node_start = false;
                } else if active == '"' && character == '"' {
                    in_quote = None;
                    at_node_start = false;
                }
                continue;
            }

            if in_plain && !at_node_start {
                if line_comment(original, index) {
                    comment_seen = true;
                    out.push_str(&original[index..]);
                    break;
                }
                if flow_depth > 0 && matches!(character, ',' | ']' | '}') {
                    in_plain = false;
                    plain_ends_line = false;
                    continue;
                }
                if character == ':' && is_mapping_colon(original, index) {
                    if let Some(column) = node_col.take() {
                        plain_parent_col = column;
                    }
                    out.push(':');
                    index += 1;
                    while index < original.len()
                        && matches!(original.as_bytes()[index], b' ' | b'\t')
                    {
                        let space = original[index..].chars().next().ok_or(())?;
                        out.push(space);
                        index += space.len_utf8();
                    }
                    in_plain = false;
                    at_node_start = true;
                    seen_tag = false;
                    plain_ends_line = false;
                    continue;
                }
                out.push(character);
                index += character.len_utf8();
                plain_ends_line = true;
                continue;
            }

            if matches!(character, ' ' | '\t' | '\r') && !at_node_start {
                out.push(character);
                index += character.len_utf8();
                continue;
            }
            if line_comment(original, index) {
                comment_seen = true;
                out.push_str(&original[index..]);
                break;
            }
            if matches!(character, ' ' | '\t' | '\r') {
                out.push(character);
                index += character.len_utf8();
                continue;
            }

            if at_node_start {
                if character == '!' {
                    if seen_tag {
                        return Err(());
                    }
                    let token_end = tag_token(original, index).ok_or(())?;
                    let normalized = normalize_tag(&original[index..token_end]);
                    let mut cursor = token_end;
                    while cursor < original.len()
                        && matches!(original.as_bytes()[cursor], b' ' | b'\t')
                    {
                        cursor += 1;
                    }
                    let rest = &original[cursor..];
                    let after = rest.trim_start_matches([' ', '\t', '\r']);
                    if after.starts_with('[') || after.starts_with('{') {
                        index = cursor;
                        at_node_start = true;
                        seen_tag = false;
                        plain_ends_line = false;
                        continue;
                    }
                    let flow_empty = after.is_empty()
                        || after.starts_with('#')
                        || after.starts_with(',')
                        || after.starts_with(']')
                        || after.starts_with('}');
                    let mut empty = flow_empty;
                    if empty
                        && (after.is_empty() || after.starts_with('#'))
                        && next_content_line(&lines, text, line_index)
                            .is_some_and(|next_indent| next_indent > leading_spaces(original))
                    {
                        empty = false;
                    }
                    if empty {
                        let target = out.len();
                        out.push_str("\"\"");
                        sites.push(TagSite {
                            target,
                            tag: normalized,
                        });
                        index = cursor;
                        at_node_start = false;
                        seen_tag = false;
                        plain_ends_line = false;
                        continue;
                    }
                    sites.push(TagSite {
                        target: out.len(),
                        tag: normalized,
                    });
                    index = cursor;
                    at_node_start = true;
                    seen_tag = true;
                    plain_ends_line = false;
                    continue;
                }
                if character == '&' {
                    let mut cursor = index + 1;
                    while cursor < original.len() {
                        let next = original[cursor..].chars().next().ok_or(())?;
                        if next.is_whitespace() || matches!(next, ',' | '[' | ']' | '{' | '}') {
                            break;
                        }
                        cursor += next.len_utf8();
                    }
                    out.push_str(&original[index..cursor]);
                    index = cursor;
                    at_node_start = true;
                    plain_ends_line = false;
                    continue;
                }
                if character == '\'' || character == '"' {
                    node_col = Some(out.len() - line_out_start);
                    out.push(character);
                    index += character.len_utf8();
                    in_quote = Some(character);
                    at_node_start = false;
                    seen_tag = false;
                    plain_ends_line = false;
                    continue;
                }
                if matches!(character, '-' | '?') && flow_depth == 0 {
                    let next = original[index + 1..].chars().next();
                    if next.is_none_or(|next| next.is_whitespace()) {
                        out.push(character);
                        index += 1;
                        while index < original.len()
                            && matches!(original.as_bytes()[index], b' ' | b'\t')
                        {
                            let space = original[index..].chars().next().ok_or(())?;
                            out.push(space);
                            index += space.len_utf8();
                        }
                        at_node_start = true;
                        seen_tag = false;
                        plain_ends_line = false;
                        continue;
                    }
                }
                if matches!(character, '|' | '>') && flow_depth == 0 {
                    out.push_str(&original[index..]);
                    opens_block = true;
                    break;
                }
                if character == '[' || character == '{' {
                    node_col = Some(out.len() - line_out_start);
                    out.push(character);
                    index += character.len_utf8();
                    flow_depth += 1;
                    at_node_start = true;
                    seen_tag = false;
                    plain_ends_line = false;
                    continue;
                }
                node_col = Some(out.len() - line_out_start);
                out.push(character);
                index += character.len_utf8();
                in_plain = true;
                at_node_start = false;
                seen_tag = false;
                plain_ends_line = true;
                continue;
            }

            if character == '[' || character == '{' {
                out.push(character);
                index += character.len_utf8();
                flow_depth += 1;
                at_node_start = true;
                seen_tag = false;
                plain_ends_line = false;
                continue;
            }
            if character == ',' && flow_depth > 0 {
                out.push(character);
                index += character.len_utf8();
                at_node_start = true;
                seen_tag = false;
                plain_ends_line = false;
                continue;
            }
            if matches!(character, ']' | '}') {
                out.push(character);
                index += character.len_utf8();
                flow_depth = flow_depth.saturating_sub(1);
                at_node_start = false;
                seen_tag = false;
                plain_ends_line = false;
                continue;
            }
            if character == ':' && is_mapping_colon(original, index) {
                if let Some(column) = node_col.take() {
                    plain_parent_col = column;
                }
                out.push(':');
                index += 1;
                while index < original.len() && matches!(original.as_bytes()[index], b' ' | b'\t') {
                    let space = original[index..].chars().next().ok_or(())?;
                    out.push(space);
                    index += space.len_utf8();
                }
                at_node_start = true;
                seen_tag = false;
                plain_ends_line = false;
                continue;
            }
            if matches!(character, ' ' | '\t' | '\r') {
                out.push(character);
                index += character.len_utf8();
                continue;
            }
            node_col = Some(out.len() - line_out_start);
            out.push(character);
            index += character.len_utf8();
            in_plain = true;
            at_node_start = false;
            seen_tag = false;
            plain_ends_line = true;
        }

        if in_quote.is_some() {
            quote = in_quote;
        }
        if opens_block {
            block_parent = Some(leading_spaces(original));
        } else if in_plain && plain_ends_line && !comment_seen {
            plain_parent = Some(plain_parent_col);
        } else {
            plain_parent = None;
        }
        out.push_str(newline);
    }

    Ok((out, sites))
}

fn collect_scalar_offsets(node: &Node, offsets: &mut Vec<usize>) {
    match &node.kind {
        NodeKind::Scalar(_) => offsets.push(node.offset),
        NodeKind::Alias(_) => {}
        NodeKind::Seq(items) => {
            for item in items {
                collect_scalar_offsets(item, offsets);
            }
        }
        NodeKind::Map(entries) => {
            for MapEntry { key, value } in entries {
                collect_scalar_offsets(key, offsets);
                collect_scalar_offsets(value, offsets);
            }
        }
    }
}

fn plain_raw_at(rewritten: &str, offset: usize) -> String {
    let Some(rest) = rewritten.get(offset..) else {
        return String::new();
    };
    let mut end = 0usize;
    for (index, character) in rest.char_indices() {
        if matches!(character, '\n' | '\r' | ',' | ']' | '}')
            || (character == '#'
                && (index == 0
                    || rest[..index]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_whitespace)))
        {
            end = index;
            break;
        }
        end = index + character.len_utf8();
    }
    js_trim(&rest[..end]).to_owned()
}

fn scalar_raw(scalar: &Scalar, rewritten: &str, offset: usize) -> String {
    match &scalar.value {
        ScalarValue::String(text) => text.clone(),
        ScalarValue::Number(_) | ScalarValue::Bool(_) => scalar
            .source
            .clone()
            .unwrap_or_else(|| plain_raw_at(rewritten, offset)),
        ScalarValue::Null => plain_raw_at(rewritten, offset),
    }
}

fn set_tag_source(scalar: &mut Scalar, tag: &str) {
    scalar.source = Some(format!("{TAG_SENTINEL}{tag}"));
}

fn parse_yaml_int(raw: &str) -> Option<i64> {
    let text = raw.trim();
    if let Ok(value) = text.parse::<i64>() {
        return Some(value);
    }
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (digits, radix) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
        .map(|rest| (rest, 16))
        .or_else(|| {
            unsigned
                .strip_prefix("0o")
                .or_else(|| unsigned.strip_prefix("0O"))
                .map(|rest| (rest, 8))
        })
        .or_else(|| {
            unsigned
                .strip_prefix("0b")
                .or_else(|| unsigned.strip_prefix("0B"))
                .map(|rest| (rest, 2))
        })?;
    let value = i64::from_str_radix(digits, radix).ok()?;
    Some(if negative { -value } else { value })
}

fn apply_scalar_tag(scalar: &mut Scalar, offset: usize, tag: &str, rewritten: &str) {
    if tag == "tag:yaml.org,2002:str" || !tag.starts_with("tag:yaml.org,2002:") {
        let raw = scalar_raw(scalar, rewritten, offset);
        scalar.value = ScalarValue::String(raw);
        set_tag_source(scalar, tag);
        return;
    }
    match tag {
        "tag:yaml.org,2002:null" => {
            scalar.value = ScalarValue::Null;
            scalar.source = None;
        }
        "tag:yaml.org,2002:bool" => {
            let raw = scalar_raw(scalar, rewritten, offset);
            match raw.trim().to_ascii_lowercase().as_str() {
                "true" => {
                    scalar.value = ScalarValue::Bool(true);
                    scalar.source = Some("true".to_owned());
                }
                "false" => {
                    scalar.value = ScalarValue::Bool(false);
                    scalar.source = Some("false".to_owned());
                }
                _ => set_tag_source(scalar, tag),
            }
        }
        "tag:yaml.org,2002:int" => {
            let raw = scalar_raw(scalar, rewritten, offset);
            if let Some(number) = parse_yaml_int(&raw) {
                scalar.value = ScalarValue::Number(serde_json::Number::from(number));
                scalar.source = Some(raw);
            } else {
                set_tag_source(scalar, tag);
            }
        }
        "tag:yaml.org,2002:float" => {
            let raw = scalar_raw(scalar, rewritten, offset);
            if let Ok(number) = raw.trim().parse::<f64>()
                && let Some(number) = serde_json::Number::from_f64(number)
            {
                scalar.value = ScalarValue::Number(number);
                scalar.source = Some(raw);
            } else {
                set_tag_source(scalar, tag);
            }
        }
        _ => {
            // Standard tags whose values are objects in JavaScript (binary,
            // timestamp, collection tags) are not literal strings for parsers.
            scalar.value = ScalarValue::Null;
            set_tag_source(scalar, tag);
        }
    }
}

fn apply_to_node(node: &mut Node, target: usize, tag: &str, rewritten: &str) {
    let offset = node.offset;
    match &mut node.kind {
        NodeKind::Scalar(scalar) => {
            if offset == target {
                apply_scalar_tag(scalar, offset, tag, rewritten);
            }
        }
        NodeKind::Alias(_) => {}
        NodeKind::Seq(items) => {
            for item in items {
                apply_to_node(item, target, tag, rewritten);
            }
        }
        NodeKind::Map(entries) => {
            for MapEntry { key, value } in entries {
                apply_to_node(key, target, tag, rewritten);
                apply_to_node(value, target, tag, rewritten);
            }
        }
    }
}

pub(super) fn apply_tags(document: &mut Document, sites: &[TagSite], rewritten: &str) {
    let mut offsets = Vec::new();
    collect_scalar_offsets(&document.contents, &mut offsets);
    for anchor in document.anchors.values() {
        collect_scalar_offsets(anchor, &mut offsets);
    }
    offsets.sort_unstable();
    offsets.dedup();
    for site in sites {
        let Some(target) = offsets
            .iter()
            .copied()
            .find(|offset| *offset >= site.target)
        else {
            continue;
        };
        apply_to_node(&mut document.contents, target, &site.tag, rewritten);
        for anchor in document.anchors.values_mut() {
            apply_to_node(anchor, target, &site.tag, rewritten);
        }
    }
}
