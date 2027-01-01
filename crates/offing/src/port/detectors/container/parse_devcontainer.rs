//! Port of `src/detectors/container/parse-devcontainer.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::required::{CoreResult, js_trim, required};

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevcontainerDeclaration {
    pub kind: String,
    pub value: String,
    pub line: usize,
}

fn string_end(chars: &[char], start: usize) -> usize {
    let mut index = start + 1;
    while index < chars.len() {
        let ch = chars[index];
        index += 1;
        if ch == '\\' && index < chars.len() {
            index += 1;
        } else if ch == '"' {
            break;
        }
    }
    index
}

fn line_comment_end(chars: &[char], start: usize) -> usize {
    let mut index = start + 2;
    while index < chars.len() && chars[index] != '\n' {
        index += 1;
    }
    index
}

fn block_comment_end(chars: &[char], start: usize) -> usize {
    let mut index = start + 2;
    while index + 1 < chars.len() {
        if chars[index] == '*' && chars[index + 1] == '/' {
            return index + 2;
        }
        index += 1;
    }
    chars.len()
}

fn blank(segment: &str) -> String {
    segment
        .chars()
        .map(|ch| if ch == '\n' { '\n' } else { ' ' })
        .collect()
}

pub fn strip_jsonc_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut result = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        let next = chars.get(index + 1).copied();
        let mut end = index + 1;
        let mut replacement = None;
        if ch == '"' {
            end = string_end(&chars, index);
        } else if ch == '/' && next == Some('/') {
            end = line_comment_end(&chars, index);
            let segment: String = chars[index..end].iter().collect();
            replacement = Some(blank(&segment));
        } else if ch == '/' && next == Some('*') {
            end = block_comment_end(&chars, index);
            let segment: String = chars[index..end].iter().collect();
            replacement = Some(blank(&segment));
        }
        if let Some(replacement) = replacement {
            result.push_str(&replacement);
        } else {
            result.extend(&chars[index..end]);
        }
        index = end;
    }
    result
}

pub fn strip_trailing_commas(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    let mut in_string = false;
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if in_string {
            if ch == '\\' && index + 1 < chars.len() {
                index += 1;
            } else if ch == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if ch == '"' {
            in_string = true;
            index += 1;
            continue;
        }
        if ch == ',' {
            let mut next_index = index + 1;
            while next_index < chars.len() && chars[next_index].is_whitespace() {
                next_index += 1;
            }
            if next_index < chars.len() && (chars[next_index] == '}' || chars[next_index] == ']') {
                chars[index] = ' ';
            }
        }
        index += 1;
    }
    chars.into_iter().collect()
}

fn image_line(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0usize;
    let mut depth = 0usize;
    let mut last_key_offset = 0usize;
    let mut expecting_key = false;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '"' {
            let start = index;
            let end = string_end(&chars, index);
            let literal: String = chars[start..end].iter().collect();
            let is_key = depth == 1 && expecting_key;
            if is_key
                && let Ok(decoded) = serde_json::from_str::<String>(&literal)
                && decoded == "image"
            {
                last_key_offset = start;
            }
            index = end;
            if is_key {
                expecting_key = false;
            }
            continue;
        }
        match ch {
            '{' => {
                depth += 1;
                if depth == 1 {
                    expecting_key = true;
                }
            }
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 1 => expecting_key = true,
            ':' if depth == 1 => expecting_key = false,
            _ => {}
        }
        index += 1;
    }
    text.chars()
        .take(last_key_offset)
        .filter(|ch| *ch == '\n')
        .count()
        + 1
}

/// Parse the `image` declaration from a devcontainer.json file without any I/O.
pub fn parse_devcontainer(contents: &str) -> CoreResult<Vec<DevcontainerDeclaration>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(Vec::new());
    }
    let stripped = strip_trailing_commas(&strip_jsonc_comments(contents));
    let Ok(parsed) = serde_json::from_str::<Value>(&stripped) else {
        return Ok(Vec::new());
    };
    let Some(object) = parsed.as_object() else {
        return Ok(Vec::new());
    };
    let Some(image) = object.get("image").and_then(Value::as_str) else {
        return Ok(Vec::new());
    };
    let trimmed = js_trim(image);
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let _ = required(Some(trimmed), "image value")?;
    if parse_image_reference(trimmed)?.is_none() {
        return Ok(Vec::new());
    }
    Ok(vec![DevcontainerDeclaration {
        kind: "image".to_owned(),
        value: trimmed.to_owned(),
        line: image_line(&stripped),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comments_and_trailing_commas_with_lines() {
        let contents = "{\n  // c\n  \"image\": \"node:16\",\n}\n";
        assert_eq!(
            parse_devcontainer(contents).unwrap(),
            vec![DevcontainerDeclaration {
                kind: "image".to_owned(),
                value: "node:16".to_owned(),
                line: 3,
            }]
        );
        assert_eq!(
            strip_jsonc_comments("/* a\nb */ x").matches('\n').count(),
            1
        );
    }
}
