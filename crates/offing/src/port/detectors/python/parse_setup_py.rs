//! Port of `src/detectors/python/parse-setup-py.ts`.

use crate::port::detectors::python::types::Declaration;
use crate::port::required::CoreResult;
use crate::port::usage::tree_sitter::{Grammar, parse_source};
use regex::Regex;
use std::sync::LazyLock;
use tree_sitter::Node;

static LITERAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^(?:'([^'\\\r\n]*)'|"([^"\\\r\n]*)")$"#).expect("literal"));

fn text<'a>(node: &Node, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn visit(node: Node, source: &str, declarations: &mut Vec<Declaration>, path: &str) {
    if node.kind() == "call" {
        let function = node
            .child_by_field_name("function")
            .map(|node| text(&node, source));
        if matches!(
            function,
            Some("setup" | "setuptools.setup" | "distutils.core.setup")
        ) && let Some(arguments) = node.child_by_field_name("arguments")
        {
            for index in 0..arguments.named_child_count() {
                let Some(argument) = arguments.named_child(index as u32) else {
                    continue;
                };
                if argument.kind() != "keyword_argument" {
                    continue;
                }
                let name = argument.child_by_field_name("name");
                if name.as_ref().map(|node| text(node, source)) != Some("python_requires") {
                    continue;
                }
                let Some(literal) = argument.child_by_field_name("value") else {
                    continue;
                };
                if literal.kind() != "string" {
                    continue;
                }
                let literal_text = text(&literal, source);
                let Some(found) = LITERAL.captures(literal_text) else {
                    continue;
                };
                let Some(value) = found.get(1).or_else(|| found.get(2)) else {
                    continue;
                };
                declarations.push(Declaration {
                    path: path.to_owned(),
                    line: (argument.start_position().row + 1) as f64,
                    value: value.as_str().to_owned(),
                    kind: "compatibility range".to_owned(),
                    identity: None,
                    notebook: None,
                });
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit(child, source, declarations, path);
    }
}

pub fn collect_setup_runtime(path: &str, contents: &str) -> CoreResult<Vec<Declaration>> {
    let Some(tree) = parse_source(Grammar::Python, contents, None)? else {
        return Ok(Vec::new());
    };
    let root = tree.root_node();
    if root.has_error() {
        return Ok(Vec::new());
    }
    let mut declarations = Vec::new();
    visit(root, contents, &mut declarations, path);
    Ok(declarations)
}
