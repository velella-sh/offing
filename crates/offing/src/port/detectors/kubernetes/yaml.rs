//! Package-local YAML helpers for the infrastructure detectors.
//!
//! The shared parser in `github_actions_matrix` handles the YAML subset used by the
//! GitHub Actions matrix code.  The infrastructure parsers need the same node model
//! plus multi-document reads, alias detection and line-preserving alias masking.

#[path = "yaml_tags.rs"]
mod yaml_tags;

use crate::port::detectors::github_actions_matrix::{
    Document, MapEntry, Node, NodeKind, Scalar, ScalarType, ScalarValue, map_get, parse_document,
};

pub use yaml_tags::scalar_tag;

/// Private-use marker replacing a YAML alias token.  A real parsed document never
/// treats a scalar starting with this character as a string literal.
pub const ALIAS_MARKER: char = '\u{e000}';

pub fn is_alias_scalar(node: &Node) -> bool {
    matches!(
        node.scalar(),
        Some(Scalar {
            value: ScalarValue::String(text),
            ..
        }) if text.starts_with(ALIAS_MARKER)
    )
}

pub fn has_alias(node: &Node) -> bool {
    match &node.kind {
        NodeKind::Alias(_) => true,
        NodeKind::Scalar(_) => is_alias_scalar(node),
        NodeKind::Seq(items) => items.iter().any(has_alias),
        NodeKind::Map(entries) => entries
            .iter()
            .any(|MapEntry { key, value }| has_alias(key) || has_alias(value)),
    }
}

fn is_flow_delimiter(character: char) -> bool {
    matches!(character, ',' | '[' | ']' | '{' | '}')
}

fn is_alias_name_character(character: char) -> bool {
    !character.is_whitespace() && !is_flow_delimiter(character)
}

fn token_start(line: &str, index: usize) -> bool {
    let before = line[..index].trim_end_matches([' ', '\t']);
    match before.chars().next_back() {
        None => true,
        Some(character) => matches!(character, ':' | '-' | '[' | '{' | ',' | '?'),
    }
}

fn line_is_block_header(code: &str) -> bool {
    let trimmed = code.trim_end_matches([' ', '\t']);
    let Some(last_line) = trimmed.lines().last() else {
        return false;
    };
    let mut value = last_line.trim_start();
    while let Some(rest) = value.strip_prefix("- ") {
        value = rest.trim_start();
    }
    if let Some((_, after)) = value.split_once(':') {
        return block_indicator(after.trim_start());
    }
    block_indicator(value)
}

fn block_indicator(rest: &str) -> bool {
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first != '|' && first != '>' {
        return false;
    }
    chars.all(|character| matches!(character, '+' | '-' | '1'..='9'))
}

/// Replace YAML alias tokens with a marker while keeping every line.  Aliases inside
/// quoted strings, comments and block scalars are left alone.
fn mask_aliases(contents: &str) -> String {
    let mut out = String::with_capacity(contents.len());
    let mut quote: Option<char> = None;
    let mut block_parent: Option<usize> = None;
    for raw_line in contents.split_inclusive('\n') {
        let newline = if raw_line.ends_with('\n') { "\n" } else { "" };
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(parent) = block_parent {
            if line.trim().is_empty() {
                out.push_str(line);
                out.push_str(newline);
                continue;
            }
            let indent = line.bytes().take_while(|byte| *byte == b' ').count();
            if indent > parent {
                out.push_str(line);
                out.push_str(newline);
                continue;
            }
            block_parent = None;
        }
        if quote.is_some() {
            // Quoted scalars can span lines; only alias masking is suppressed here.
            out.push_str(line);
            out.push_str(newline);
            let mut escaped = false;
            for character in line.chars() {
                if let Some(active) = quote {
                    if active == '"' && escaped {
                        escaped = false;
                    } else if active == '"' && character == '\\' {
                        escaped = true;
                    } else if character == active {
                        quote = None;
                    }
                }
            }
            continue;
        }
        let mut masked = String::with_capacity(line.len());
        let mut chars = line.char_indices().peekable();
        let mut in_quote: Option<char> = None;
        let mut escaped = false;
        let mut comment = false;
        while let Some((index, character)) = chars.next() {
            if comment {
                masked.push(character);
                continue;
            }
            if let Some(active) = in_quote {
                masked.push(character);
                if active == '"' && escaped {
                    escaped = false;
                } else if active == '"' && character == '\\' {
                    escaped = true;
                } else if character == active {
                    in_quote = None;
                }
                continue;
            }
            if character == '"' || character == '\'' {
                in_quote = Some(character);
                masked.push(character);
                continue;
            }
            if character == '#'
                && (index == 0
                    || line[..index]
                        .chars()
                        .next_back()
                        .is_some_and(|previous| previous.is_whitespace()))
            {
                comment = true;
                masked.push(character);
                continue;
            }
            if character == '*' && token_start(line, index) {
                let name_start = index + character.len_utf8();
                let mut end = name_start;
                for (offset, next) in line[name_start..].char_indices() {
                    if !is_alias_name_character(next) {
                        break;
                    }
                    end = name_start + offset + next.len_utf8();
                }
                if end > name_start {
                    masked.push(ALIAS_MARKER);
                    while let Some((next_index, _)) = chars.peek().copied() {
                        if next_index >= end {
                            break;
                        }
                        chars.next();
                    }
                    continue;
                }
            }
            masked.push(character);
        }
        quote = in_quote;
        if quote.is_none() && !comment {
            let code_part = match masked.find('#') {
                Some(index)
                    if index == 0
                        || masked[..index]
                            .chars()
                            .next_back()
                            .is_some_and(|c| c.is_whitespace()) =>
                {
                    &masked[..index]
                }
                _ => masked.as_str(),
            };
            if line_is_block_header(code_part) {
                block_parent = Some(line.bytes().take_while(|byte| *byte == b' ').count());
            }
        }
        out.push_str(&masked);
        out.push_str(newline);
    }
    out
}

fn add_line_offset(node: &mut Node, offset: usize) {
    node.line += offset;
    match &mut node.kind {
        NodeKind::Scalar(_) | NodeKind::Alias(_) => {}
        NodeKind::Seq(items) => {
            for item in items {
                add_line_offset(item, offset);
            }
        }
        NodeKind::Map(entries) => {
            for entry in entries {
                add_line_offset(&mut entry.key, offset);
                add_line_offset(&mut entry.value, offset);
            }
        }
    }
}

fn add_document_line_offset(document: &mut Document, offset: usize) {
    if offset == 0 {
        return;
    }
    add_line_offset(&mut document.contents, offset);
    for node in document.anchors.values_mut() {
        add_line_offset(node, offset);
    }
}

fn parse_masked_single(text: &str) -> Result<Option<Document>, ()> {
    let Some(document) = parse_document(text) else {
        return Err(());
    };
    Ok(Some(document))
}

fn parse_with_tags(contents: &str) -> Result<Option<Document>, ()> {
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let (rewritten, sites) = yaml_tags::preprocess_tags(text)?;
    let masked = mask_aliases(&rewritten);
    let mut document = parse_masked_single(&masked)?;
    if let Some(document) = &mut document {
        yaml_tags::apply_tags(document, &sites, &rewritten);
    }
    Ok(document)
}

/// Parse one document.  `Err(())` means the input had a syntax error.
#[allow(clippy::result_unit_err)]
pub fn parse_single(contents: &str) -> Result<Option<Document>, ()> {
    parse_with_tags(contents)
}

/// Parse one document with tags applied while keeping YAML aliases as resolvable nodes.
/// Callers that resolve `env` and `matrix` references need the anchor identity preserved.
#[allow(clippy::result_unit_err)]
pub fn parse_single_preserving_aliases(contents: &str) -> Result<Option<Document>, ()> {
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let (rewritten, sites) = yaml_tags::preprocess_tags(text)?;
    let Some(mut document) = parse_document(&rewritten) else {
        return Err(());
    };
    yaml_tags::apply_tags(&mut document, &sites, &rewritten);
    Ok(Some(document))
}

fn is_doc_marker(line: &str, marker: &str) -> bool {
    let Some(rest) = line.strip_prefix(marker) else {
        return false;
    };
    let rest = rest.trim_start_matches([' ', '\t']);
    rest.is_empty() || rest.starts_with('#')
}

fn is_directive_or_trivia(line: &str) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    trimmed.is_empty() || trimmed.starts_with('#') || line.starts_with('%')
}

/// Parse every document like `yaml.parseAllDocuments`.  Each item is either a
/// parsed document or a syntax error for that document.
pub fn parse_all(contents: &str) -> Vec<Result<Document, ()>> {
    let lines: Vec<&str> = if contents.is_empty() {
        Vec::new()
    } else {
        let mut collected: Vec<&str> = contents.split('\n').collect();
        if contents.ends_with('\n') {
            collected.pop();
        }
        collected
            .into_iter()
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .collect()
    };
    let mut chunks: Vec<(usize, String)> = Vec::new();
    let mut current: Option<(usize, Vec<String>)> = None;
    let mut prefix: Vec<String> = Vec::new();
    let mut prefix_has_content = false;
    let mut prefix_start = 1usize;

    let finish = |target: &mut Vec<(usize, String)>, start: usize, lines: &[String]| {
        let text = lines.join("\n");
        target.push((start, text));
    };

    for (index, line) in lines.iter().enumerate() {
        let line_no = index + 1;
        if is_doc_marker(line, "---") {
            if let Some((start, collected)) = current.take() {
                finish(&mut chunks, start, &collected);
            } else if prefix_has_content {
                finish(&mut chunks, prefix_start, &prefix);
            }
            prefix.clear();
            prefix_has_content = false;
            current = Some((line_no, vec![(*line).to_owned()]));
            continue;
        }
        if is_doc_marker(line, "...") {
            if let Some((start, collected)) = current.take() {
                finish(&mut chunks, start, &collected);
            } else if prefix_has_content {
                finish(&mut chunks, prefix_start, &prefix);
            }
            prefix.clear();
            prefix_has_content = false;
            continue;
        }
        if let Some((_, collected)) = current.as_mut() {
            collected.push((*line).to_owned());
        } else {
            if prefix.is_empty() {
                prefix_start = line_no;
            }
            if !is_directive_or_trivia(line) {
                prefix_has_content = true;
            }
            prefix.push((*line).to_owned());
        }
    }
    if let Some((start, collected)) = current.take() {
        finish(&mut chunks, start, &collected);
    } else if prefix_has_content {
        finish(&mut chunks, prefix_start, &prefix);
    }

    chunks
        .into_iter()
        .map(|(start, text)| {
            // `---` at the start of a chunk is still a valid document marker for
            // the shared parser; document directives are ignored.
            let text = if text.contains("%YAML") || text.contains("%TAG") {
                text.lines()
                    .map(|line| {
                        if line.trim_start().starts_with('%') {
                            ""
                        } else {
                            line
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                text
            };
            let stripped = text.strip_prefix('\u{feff}').unwrap_or(&text);
            let (rewritten, sites) = yaml_tags::preprocess_tags(stripped)?;
            let masked = mask_aliases(&rewritten);
            let mut document = parse_masked_single(&masked)?;
            if let Some(document) = &mut document {
                yaml_tags::apply_tags(document, &sites, &rewritten);
                add_document_line_offset(document, start.saturating_sub(1));
            }
            Ok(document.unwrap_or_else(empty_document))
        })
        .collect()
}

fn empty_document() -> Document {
    Document {
        contents: Node {
            kind: NodeKind::Scalar(Scalar {
                value: ScalarValue::Null,
                source: None,
                scalar_type: ScalarType::Plain,
            }),
            line: 1,
            offset: 0,
        },
        anchors: std::collections::HashMap::new(),
    }
}

pub fn map_get_node<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    if let Some(value) = map_get(node, key) {
        return Some(value);
    }
    node.map_entries()?.iter().find_map(|entry| {
        let key_node = &entry.key;
        let scalar = key_node.scalar()?;
        match &scalar.value {
            ScalarValue::String(text) if text == key => Some(&entry.value),
            _ => None,
        }
    })
}

pub fn map_has_key(node: &Node, key: &str) -> bool {
    node.map_entries().is_some_and(|entries| {
        entries.iter().any(|entry| {
            matches!(
                entry.key.scalar().map(|scalar| &scalar.value),
                Some(ScalarValue::String(text)) if text == key
            )
        })
    })
}

/// The string value of a plain or quoted scalar, as the YAML node exposes it.
pub fn scalar_string(node: &Node) -> Option<&str> {
    match &node.scalar()?.value {
        ScalarValue::String(text) if !text.starts_with(ALIAS_MARKER) => Some(text),
        _ => None,
    }
}
