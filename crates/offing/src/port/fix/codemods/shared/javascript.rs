//! Port of `src/fix/codemods/shared/javascript.ts`.

use tree_sitter::Node;

use crate::port::fix::codemods::shared::ast::{child_by_field, named_child_nodes, node_text};

/// Whether a call uses optional chaining, including the TypeScript grammar's dropped `?.` node.
pub fn optional_call(call: Node<'_>, callee: Node<'_>, source: &str) -> bool {
    if child_by_field(call, "optional_chain").is_some() {
        return true;
    }
    let gap = match child_by_field(call, "arguments") {
        Some(args) => {
            let start = callee.end_byte().min(source.len());
            let end = args.start_byte().min(source.len());
            if start <= end && source.is_char_boundary(start) && source.is_char_boundary(end) {
                &source[start..end]
            } else {
                ""
            }
        }
        None => "",
    };
    node_text(callee, source).contains("?.") || gap.contains("?.")
}

/// The module `require("m")` reads, including the `node:` prefix, or `None` for any other expression.
pub fn required_module(node: Option<Node<'_>>, source: &str) -> Option<String> {
    let node = node?;
    if node.kind() != "call_expression" {
        return None;
    }
    let callee = child_by_field(node, "function")?;
    if callee.kind() != "identifier" || node_text(callee, source) != "require" {
        return None;
    }
    let arguments = child_by_field(node, "arguments")?;
    let argument = named_child_nodes(arguments).into_iter().next()?;
    if argument.kind() != "string" {
        return None;
    }
    Some(normalize_module(&unquote(node_text(argument, source))))
}

/// A module specifier without the `node:` prefix, which names the same built-in module.
pub fn normalize_module(module: &str) -> String {
    module.strip_prefix("node:").unwrap_or(module).to_owned()
}

/// The text of a string literal without its surrounding quote.
pub fn unquote(text: &str) -> String {
    let mut value = text;
    if value.starts_with(['"', '\'', '`']) {
        value = &value[1..];
    }
    if value.ends_with(['"', '\'', '`']) && !value.is_empty() {
        value = &value[..value.len() - 1];
    }
    value.to_owned()
}
