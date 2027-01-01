//! Port of `src/detectors/container/parse-manifest.ts`.

use crate::port::detectors::container::parse_compose::{ComposeDeclaration, MAXIMUM_INPUT_BYTES};
use crate::port::detectors::container::parse_image::{is_interpolated, parse_image_reference};
use crate::port::detectors::github_actions_matrix::{
    Document, Node, NodeKind, ScalarValue, key_text, map_get, parse_document,
};
use crate::port::required::{CoreResult, js_trim};

fn single_documents(contents: &str) -> Vec<(usize, String)> {
    let mut documents = Vec::new();
    let mut start_line = 0usize;
    let mut lines: Vec<&str> = Vec::new();
    let all: Vec<&str> = contents.split('\n').collect();
    let count = if contents.ends_with('\n') {
        all.len().saturating_sub(1)
    } else {
        all.len()
    };
    let mut flush = |start_line: usize, lines: &mut Vec<&str>| {
        if lines.is_empty() {
            return;
        }
        let mut text = String::new();
        for _ in 0..start_line {
            text.push('\n');
        }
        text.push_str(&lines.join("\n"));
        documents.push((start_line, text));
        lines.clear();
    };
    for (index, raw) in all[..count].iter().enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let trimmed = line.trim_end();
        let document_marker = (trimmed == "---"
            || trimmed.starts_with("--- ")
            || trimmed.starts_with("---\t"))
            || (trimmed == "..." || trimmed.starts_with("... ") || trimmed.starts_with("...\t"));
        if document_marker {
            flush(start_line, &mut lines);
            start_line = index + 1;
            continue;
        }
        lines.push(line);
    }
    flush(start_line, &mut lines);
    documents
}

fn visit_node(node: &Node, declarations: &mut Vec<ComposeDeclaration>) {
    match &node.kind {
        NodeKind::Map(entries) => {
            for entry in entries {
                let key = key_text(&entry.key);
                if (key == "containers" || key == "initContainers")
                    && let NodeKind::Seq(items) = &entry.value.kind
                    && !matches!(entry.value.kind, NodeKind::Alias(_))
                {
                    for item in items {
                        let Some(image) = (item.is_map()).then(|| map_get(item, "image")).flatten()
                        else {
                            continue;
                        };
                        let NodeKind::Scalar(scalar) = &image.kind else {
                            continue;
                        };
                        let ScalarValue::String(raw) = &scalar.value else {
                            continue;
                        };
                        let value = js_trim(raw).to_owned();
                        let line = image.line;
                        if is_interpolated(&value).unwrap_or(false) {
                            declarations.push(ComposeDeclaration {
                                kind: "dynamic".to_owned(),
                                value,
                                line,
                            });
                        } else if parse_image_reference(&value).ok().flatten().is_some() {
                            declarations.push(ComposeDeclaration {
                                kind: "image".to_owned(),
                                value,
                                line,
                            });
                        }
                    }
                }
                visit_node(&entry.key, declarations);
                visit_node(&entry.value, declarations);
            }
        }
        NodeKind::Seq(items) => {
            for item in items {
                visit_node(item, declarations);
            }
        }
        _ => {}
    }
}

fn parse_document_images(document: &Document) -> Vec<ComposeDeclaration> {
    let root = &document.contents;
    if !root.is_map() || map_get(root, "apiVersion").is_none() || map_get(root, "kind").is_none() {
        return Vec::new();
    }
    let mut declarations = Vec::new();
    visit_node(root, &mut declarations);
    declarations
}

/// Pure, bounded parser for `containers[].image` and `initContainers[].image`.
pub fn parse_manifest_images(contents: &str) -> CoreResult<Vec<ComposeDeclaration>> {
    if contents.len() > MAXIMUM_INPUT_BYTES || !contents.contains("apiVersion") {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    for (_, text) in single_documents(contents) {
        let Some(document) = parse_document(&text) else {
            continue;
        };
        declarations.extend(parse_document_images(&document));
    }
    Ok(declarations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_multiple_documents_with_global_lines() {
        let contents = "apiVersion: v1\nkind: Pod\nspec:\n  containers:\n    - image: node:16\n---\napiVersion: v1\nkind: Pod\nspec:\n  initContainers:\n    - image: redis:5\n";
        let parsed = parse_manifest_images(contents).unwrap();
        assert_eq!(
            parsed
                .iter()
                .map(|item| (item.value.as_str(), item.line))
                .collect::<Vec<_>>(),
            vec![("node:16", 5), ("redis:5", 11)]
        );
    }
}
