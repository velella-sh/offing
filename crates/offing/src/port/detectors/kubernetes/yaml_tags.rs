//! YAML tag handling for the package-local infrastructure YAML subset.
//!
//! The shared YAML parser does not parse tags.  We replace tag tokens with spaces
//! (keeping byte offsets, columns and lines), then apply the tag semantics to the
//! parsed scalar nodes.  Custom tags and `!!str` produce ordinary string scalars;
//! `scalar_tag` exposes the original normalized tag so parsers that reject custom
//! tags can match the JavaScript `yaml` library.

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

fn token_start(line: &str, index: usize) -> bool {
    let bytes = line.as_bytes();
    let mut previous = index;
    while previous > 0 && matches!(bytes[previous - 1], b' ' | b'\t') {
        previous -= 1;
    }
    if previous == 0 {
        return true;
    }
    let structural = matches!(bytes[previous - 1], b':' | b'?' | b'[' | b'{' | b',');
    if structural {
        // A `:` in a URL or a plain scalar is not a mapping separator.
        return previous > 0;
    }
    if bytes[previous - 1] == b'-' {
        let before_dash = previous - 1;
        let dash_indicator = before_dash == 0 || matches!(bytes[before_dash - 1], b' ' | b'\t');
        return dash_indicator && previous < index;
    }
    let token_start = (0..previous)
        .rev()
        .find(|position| {
            matches!(
                bytes[*position],
                b' ' | b'\t' | b':' | b'?' | b'[' | b'{' | b',' | b'-'
            )
        })
        .map(|position| position + 1)
        .unwrap_or(0);
    let token = &line[token_start..previous];
    if token.starts_with('&') {
        let anchor_start = token_start;
        let before_anchor = line[..anchor_start].trim_end_matches([' ', '\t']);
        return before_anchor.is_empty()
            || before_anchor
                .as_bytes()
                .last()
                .is_some_and(|byte| matches!(byte, b':' | b'?' | b'[' | b'{' | b',' | b'-'));
    }
    false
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
    let bytes = text.as_bytes();
    while start < bytes.len() {
        let end = text[start..]
            .find('\n')
            .map(|offset| start + offset)
            .unwrap_or(bytes.len());
        let next = if end < bytes.len() { end + 1 } else { end };
        lines.push((start, end, next));
        start = next;
    }
    if text.is_empty() {
        return lines;
    }
    if text.ends_with('\n') {
        return lines;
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

fn code_part(line: &str, comment: Option<usize>) -> &str {
    let end = comment.unwrap_or(line.len());
    line[..end].trim_end_matches([' ', '\t', '\r'])
}

fn block_header(line: &str, comment: Option<usize>) -> bool {
    let code = code_part(line, comment);
    let Some(last_line) = code.lines().last() else {
        return false;
    };
    let mut value = last_line.trim_start();
    while let Some(rest) = value.strip_prefix("- ") {
        value = rest.trim_start();
    }
    if let Some((_, after)) = value.split_once(':') {
        let after = after.trim_start();
        let mut chars = after.chars();
        return matches!(chars.next(), Some('|' | '>'))
            && chars.all(|character| matches!(character, '+' | '-' | '1'..='9'));
    }
    let mut chars = value.chars();
    matches!(chars.next(), Some('|' | '>'))
        && chars.all(|character| matches!(character, '+' | '-' | '1'..='9'))
}

fn quoted_closed(quote: char, line: &str, start: usize) -> Option<usize> {
    let mut index = start;
    let mut escaped = false;
    while index < line.len() {
        let character = line[index..].chars().next()?;
        if quote == '"' && escaped {
            escaped = false;
        } else if quote == '"' && character == '\\' {
            escaped = true;
        } else if character == quote {
            return Some(index + character.len_utf8());
        }
        index += character.len_utf8();
    }
    None
}

/// Strip tags from `text`, returning the rewritten bytes and tag placements.
pub(super) fn preprocess_tags(text: &str) -> Result<(String, Vec<TagSite>), ()> {
    let mut bytes = text.as_bytes().to_vec();
    let lines = line_bounds(text);
    let mut sites = Vec::new();
    let mut block_parent: Option<usize> = None;
    let mut quote: Option<char> = None;

    for (line_index, &(start, end, _)) in lines.iter().enumerate() {
        let original_line = &text[start..end];
        let line = original_line;
        if let Some(parent) = block_parent {
            let trimmed = original_line.trim_start_matches([' ', '\t']);
            if trimmed.is_empty()
                || trimmed.starts_with('#')
                || leading_spaces(original_line) > parent
            {
                continue;
            }
            block_parent = None;
        }
        if let Some(active) = quote {
            if let Some(close) = quoted_closed(active, original_line, 0) {
                let _ = close;
                quote = None;
            }
            continue;
        }

        let mut in_quote: Option<char> = None;
        let mut comment: Option<usize> = None;
        let mut index = 0usize;
        while index < line.len() {
            let character = line[index..].chars().next().ok_or(())?;
            if let Some(active) = in_quote {
                if active == '"' && character == '\\' {
                    index += 1;
                    index += line[index..].chars().next().ok_or(())?.len_utf8();
                    continue;
                }
                if character == active {
                    in_quote = None;
                }
                index += character.len_utf8();
                continue;
            }
            if character == '"' || character == '\'' {
                in_quote = Some(character);
                index += character.len_utf8();
                continue;
            }
            if character == '#'
                && (index == 0
                    || line[..index]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_whitespace))
            {
                comment = Some(index);
                break;
            }
            if character != '!' || !token_start(line, index) {
                index += character.len_utf8();
                continue;
            }
            let token_end = tag_token(line, index).ok_or(())?;
            let token = &line[index..token_end];
            let normalized = normalize_tag(token);
            let start_offset = start + index;
            let end_offset = start + token_end;
            let mut cursor = token_end;
            while cursor < line.len() && matches!(line.as_bytes()[cursor], b' ' | b'\t') {
                cursor += 1;
            }
            if line[cursor..].starts_with('!') {
                return Err(());
            }
            let rest = &line[cursor..];
            let after = rest.trim_start_matches([' ', '\t', '\r']);
            let flow_empty = after.starts_with(',')
                || after.starts_with(']')
                || after.starts_with('}')
                || after.starts_with('#')
                || after.is_empty();
            let collection = after.starts_with('[') || after.starts_with('{');
            let mut empty = flow_empty;
            if empty && after.is_empty() {
                let next_indent = next_content_line(&lines, text, line_index);
                if next_indent.is_some_and(|indent| indent > leading_spaces(original_line)) {
                    empty = false;
                }
            }
            if collection {
                for byte in &mut bytes[start_offset..end_offset] {
                    *byte = b' ';
                }
            } else if empty && token_end - index >= 2 {
                bytes[start_offset] = b'"';
                bytes[start_offset + 1] = b'"';
                for byte in &mut bytes[start_offset + 2..end_offset] {
                    *byte = b' ';
                }
                sites.push(TagSite {
                    target: start_offset,
                    tag: normalized,
                });
            } else {
                for byte in &mut bytes[start_offset..end_offset] {
                    *byte = b' ';
                }
                sites.push(TagSite {
                    target: end_offset,
                    tag: normalized,
                });
            }
            // Keep scanning after the tag for anchors, comments and multiline quotes.
            index = token_end;
        }
        if in_quote.is_some() {
            quote = in_quote;
            continue;
        }
        let processed_line = std::str::from_utf8(&bytes[start..end]).map_err(|_| ())?;
        if comment.is_none() && block_header(processed_line, None) {
            block_parent = Some(leading_spaces(original_line));
        } else if let Some(position) = comment
            && block_header(processed_line, Some(position))
        {
            block_parent = Some(leading_spaces(original_line));
        }
    }
    let rewritten = String::from_utf8(bytes).map_err(|_| ())?;
    Ok((rewritten, sites))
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

fn plain_raw_at(original: &str, offset: usize) -> String {
    let Some(rest) = original.get(offset..) else {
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

fn scalar_raw(scalar: &Scalar, original: &str, offset: usize) -> String {
    match &scalar.value {
        ScalarValue::String(text) => text.clone(),
        ScalarValue::Number(_) | ScalarValue::Bool(_) => scalar
            .source
            .clone()
            .unwrap_or_else(|| plain_raw_at(original, offset)),
        ScalarValue::Null => plain_raw_at(original, offset),
    }
}

fn apply_scalar_tag(scalar: &mut Scalar, offset: usize, tag: &str, original: &str) {
    if tag == "tag:yaml.org,2002:str" || !tag.starts_with("tag:yaml.org,2002:") {
        let raw = scalar_raw(scalar, original, offset);
        scalar.value = ScalarValue::String(raw);
        scalar.source = Some(format!("{TAG_SENTINEL}{tag}"));
        return;
    }
    match tag {
        "tag:yaml.org,2002:null" => {
            scalar.value = ScalarValue::Null;
            scalar.source = None;
        }
        "tag:yaml.org,2002:bool" => {
            let raw = scalar_raw(scalar, original, offset);
            if let Some(flag) = match raw.trim().to_ascii_lowercase().as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            } {
                scalar.value = ScalarValue::Bool(flag);
                scalar.source = Some(if flag { "true" } else { "false" }.to_owned());
            }
        }
        "tag:yaml.org,2002:int" => {
            let raw = scalar_raw(scalar, original, offset);
            if let Ok(number) = raw.trim().parse::<i64>() {
                scalar.value = ScalarValue::Number(serde_json::Number::from(number));
                scalar.source = Some(raw);
            }
        }
        "tag:yaml.org,2002:float" => {
            let raw = scalar_raw(scalar, original, offset);
            if let Ok(number) = raw.trim().parse::<f64>()
                && let Some(number) = serde_json::Number::from_f64(number)
            {
                scalar.value = ScalarValue::Number(number);
                scalar.source = Some(raw);
            }
        }
        _ => {
            // Standard tags whose values are objects/buffers in JavaScript (binary,
            // timestamp, collection tags) are not literal strings for the parsers.
            scalar.value = ScalarValue::Null;
            scalar.source = None;
        }
    }
}

fn apply_to_node(node: &mut Node, target: usize, tag: &str, original: &str) {
    let offset = node.offset;
    match &mut node.kind {
        NodeKind::Scalar(scalar) => {
            if offset == target {
                apply_scalar_tag(scalar, offset, tag, original);
            }
        }
        NodeKind::Alias(_) => {}
        NodeKind::Seq(items) => {
            for item in items {
                apply_to_node(item, target, tag, original);
            }
        }
        NodeKind::Map(entries) => {
            for MapEntry { key, value } in entries {
                apply_to_node(key, target, tag, original);
                apply_to_node(value, target, tag, original);
            }
        }
    }
}

pub(super) fn apply_tags(document: &mut Document, sites: &[TagSite], original: &str) {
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
        apply_to_node(&mut document.contents, target, &site.tag, original);
        for anchor in document.anchors.values_mut() {
            apply_to_node(anchor, target, &site.tag, original);
        }
    }
}
