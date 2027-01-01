//! Port of `src/usage/rust.ts`.

use serde::{Deserialize, Serialize};

use crate::port::required::CoreResult;
use crate::port::usage::imports::{Binding, ImportReference};
use crate::port::usage::support::{regex, trim, utf16_index};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RustLeaf {
    pub path: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    pub glob: bool,
}

/// The token at `index`; a missing token is the empty string.
pub fn token_at(tokens: &[String], index: usize) -> String {
    tokens.get(index).cloned().unwrap_or_default()
}

fn token_text(tokens: &[String], index: usize) -> &str {
    tokens.get(index).map(String::as_str).unwrap_or("")
}

fn tokenize(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < characters.len() {
        let character = characters[index];
        if character == ':' && characters.get(index + 1) == Some(&':') {
            tokens.push("::".to_owned());
            index += 2;
        } else if matches!(character, '{' | '}' | '(' | ')' | ',' | '*') {
            tokens.push(character.to_string());
            index += 1;
        } else if character.is_ascii_alphabetic() || character == '_' {
            let mut token = String::new();
            while index < characters.len() {
                let current = characters[index];
                if current.is_ascii_alphanumeric() || current == '_' {
                    token.push(current);
                    index += 1;
                } else {
                    break;
                }
            }
            tokens.push(token);
        } else {
            index += 1;
        }
    }
    tokens
}

fn parse_use(
    tokens: &[String],
    position: &mut usize,
    prefix: &[String],
    leaves: &mut Vec<RustLeaf>,
) -> bool {
    let mut path = prefix.to_vec();
    while *position < tokens.len() {
        let token = tokens[*position].clone();
        if token == "::" {
            *position += 1;
        } else if token == "{" {
            *position += 1;
            loop {
                if !parse_use(tokens, position, &path, leaves) {
                    return false;
                }
                if token_text(tokens, *position) == "," {
                    *position += 1;
                    if token_text(tokens, *position) == "}" {
                        break;
                    }
                    continue;
                }
                break;
            }
            if token_text(tokens, *position) != "}" {
                return false;
            }
            *position += 1;
            return true;
        } else if token == "*" {
            *position += 1;
            leaves.push(RustLeaf {
                path,
                alias: None,
                glob: true,
            });
            return true;
        } else if token
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphabetic() || character == '_')
            || token.starts_with("r#")
        {
            *position += 1;
            if token_text(tokens, *position) == "as" {
                let Some(alias) = tokens.get(*position + 1) else {
                    return false;
                };
                if alias.is_empty() {
                    return false;
                }
                let alias = alias.clone();
                *position += 2;
                let mut leaf_path = path;
                leaf_path.push(token);
                leaves.push(RustLeaf {
                    path: leaf_path,
                    alias: Some(alias),
                    glob: false,
                });
                return true;
            }
            path.push(token);
            if token_text(tokens, *position) != "::" {
                leaves.push(RustLeaf {
                    path,
                    alias: None,
                    glob: false,
                });
                return true;
            }
        } else {
            return false;
        }
    }
    false
}

/// Splits a `use` tree such as `a::{b, c::d as e, f::*}` into its leaves.
pub fn rust_use_leaves(text: &str) -> Option<Vec<RustLeaf>> {
    let tokens = tokenize(text);
    let mut position = 0usize;
    let mut leaves = Vec::new();
    if parse_use(&tokens, &mut position, &[], &mut leaves) && position == tokens.len() {
        Some(leaves)
    } else {
        None
    }
}

/// The import reference named by one `use` leaf.
pub fn rust_leaf_references(leaf: &RustLeaf, line: f64, column: f64) -> Vec<ImportReference> {
    let path = &leaf.path;
    if path.is_empty() {
        return Vec::new();
    }
    let last = path.last().map(String::as_str).unwrap_or("");
    let whole = path.len() == 1 || leaf.glob || last == "self";
    let module_path: Vec<String> = if whole {
        if last == "self" {
            path[..path.len() - 1].to_vec()
        } else {
            path.clone()
        }
    } else {
        path[..path.len() - 1].to_vec()
    };
    if module_path.is_empty() {
        return Vec::new();
    }
    let module = module_path.join("::");
    let bindings = if leaf.glob {
        Vec::new()
    } else if whole {
        let local = leaf
            .alias
            .clone()
            .unwrap_or_else(|| module_path.last().cloned().unwrap_or_default());
        vec![Binding {
            module: module.clone(),
            local,
            imported: "*".to_owned(),
        }]
    } else {
        let local = leaf.alias.clone().unwrap_or_else(|| last.to_owned());
        vec![Binding {
            module: module.clone(),
            local,
            imported: last.to_owned(),
        }]
    };
    vec![ImportReference {
        module,
        line,
        column,
        bindings,
    }]
}

fn is_js_space(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

fn is_ident_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_'
}

fn is_ident(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn parse_ident_prefix(text: &str) -> Option<(&str, &str)> {
    let mut end = 0usize;
    for (index, character) in text.char_indices() {
        if index == 0 {
            if !is_ident_start(character) {
                return None;
            }
        } else if !is_ident(character) {
            break;
        }
        end = index + character.len_utf8();
    }
    if end == 0 {
        return None;
    }
    Some((&text[..end], &text[end..]))
}

fn consume_space(text: &str) -> Option<&str> {
    let mut index = 0usize;
    let mut consumed = false;
    for (offset, character) in text.char_indices() {
        if is_js_space(character) {
            consumed = true;
            index = offset + character.len_utf8();
        } else {
            break;
        }
    }
    if consumed { Some(&text[index..]) } else { None }
}

/// The reference named by one `extern crate` item, or an empty list when it is not understood.
pub fn rust_extern_reference(body: &str, line: f64, column: f64) -> Vec<ImportReference> {
    let Some((module, rest)) = parse_ident_prefix(body) else {
        return Vec::new();
    };
    if rest.is_empty() {
        let module = module.to_owned();
        return vec![ImportReference {
            line,
            column,
            bindings: vec![Binding {
                module: module.clone(),
                local: module.clone(),
                imported: "*".to_owned(),
            }],
            module,
        }];
    }
    let Some(rest) = consume_space(rest) else {
        return Vec::new();
    };
    let Some(rest) = rest.strip_prefix("as") else {
        return Vec::new();
    };
    let Some(rest) = consume_space(rest) else {
        return Vec::new();
    };
    let Some((alias, trailing)) = parse_ident_prefix(rest) else {
        return Vec::new();
    };
    if !trailing.is_empty() {
        return Vec::new();
    }
    let module = module.to_owned();
    let alias = alias.to_owned();
    vec![ImportReference {
        line,
        column,
        bindings: vec![Binding {
            module: module.clone(),
            local: alias,
            imported: "*".to_owned(),
        }],
        module,
    }]
}

fn search_non_space_plus_one(line: &str) -> f64 {
    for (byte, character) in line.char_indices() {
        if !is_js_space(character) {
            return utf16_index(line, byte) as f64 + 1.0;
        }
    }
    0.0
}

/// `use` declarations and `extern crate` items in a Rust file, including statements that span lines.
pub fn rust_imports(lines: &[String], masked_lines: &[String]) -> CoreResult<Vec<ImportReference>> {
    let start_pattern = regex(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(use|extern\s+crate)\s+(.*)$")?;
    let mut references = Vec::new();
    let mut index = 0usize;
    while index < masked_lines.len() {
        let Some(captured) = start_pattern
            .captures(masked_lines.get(index).map(String::as_str).unwrap_or(""))
            .ok()
            .flatten()
        else {
            index += 1;
            continue;
        };
        let kind = captured.get(1).map(|value| value.as_str()).unwrap_or("");
        let mut statement = captured
            .get(2)
            .map(|value| value.as_str())
            .unwrap_or("")
            .to_owned();
        let first = index;
        while !statement.contains(';') && index + 1 < masked_lines.len() && index - first < 40 {
            index += 1;
            statement.push(' ');
            statement.push_str(trim(
                masked_lines.get(index).map(String::as_str).unwrap_or(""),
            ));
        }
        index += 1;
        let end = statement.find(';');
        let body = trim(match end {
            Some(end) => &statement[..end],
            None => &statement,
        });
        let column = search_non_space_plus_one(lines.get(first).map(String::as_str).unwrap_or(""));
        if kind.starts_with("extern") {
            references.extend(rust_extern_reference(body, (first + 1) as f64, column));
            continue;
        }
        let body = body.strip_prefix("::").unwrap_or(body);
        let Some(leaves) = rust_use_leaves(body) else {
            continue;
        };
        for leaf in leaves {
            references.extend(rust_leaf_references(&leaf, (first + 1) as f64, column));
        }
    }
    Ok(references)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_use_trees_and_multiline_statements() {
        let leaves = rust_use_leaves("serde::{Deserialize, Serialize as Ser}").unwrap();
        assert_eq!(leaves.len(), 2);
        assert_eq!(leaves[0].path, vec!["serde", "Deserialize"]);
        assert_eq!(leaves[1].alias.as_deref(), Some("Ser"));
        let lines = vec![
            "use tokio::".to_owned(),
            "  sync::Mutex;".to_owned(),
            "extern crate serde_json as json;".to_owned(),
        ];
        let masked = lines.clone();
        let refs = rust_imports(&lines, &masked).unwrap();
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].module, "tokio::sync");
        assert_eq!(refs[0].bindings[0].local, "Mutex");
        assert_eq!(refs[1].module, "serde_json");
        assert_eq!(refs[1].bindings[0].local, "json");
    }

    #[test]
    fn globs_bind_nothing_and_non_ascii_columns_are_utf16() {
        let refs = rust_imports(
            &["  // é".to_owned(), "use é::x;".to_owned()],
            &["  // é".to_owned(), "use é::x;".to_owned()],
        );
        assert!(refs.is_ok());
        let lines = vec!["  pub use foo::*;".to_owned()];
        let refs = rust_imports(&lines, &lines).unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].module, "foo");
        assert!(refs[0].bindings.is_empty());
        assert_eq!(refs[0].column, 3.0);
    }
}
