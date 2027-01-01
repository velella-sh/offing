//! Port of `src/fix/codemods/shared/ast.ts` over native tree-sitter nodes.

use std::collections::BTreeMap;

use tree_sitter::Node;

use crate::port::fix::codemods::shared::edits::utf16_offset;

/// The named children of a node, with the holes a partial parse leaves between them removed.
pub fn named_child_nodes(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

/// Every node below `root` whose kind is one of `types`, in source traversal order.
pub fn descendants_of_type<'a>(root: Node<'a>, types: &[&str]) -> Vec<Node<'a>> {
    fn visit<'a>(node: Node<'a>, types: &[&str], out: &mut Vec<Node<'a>>) {
        if types.contains(&node.kind()) {
            out.push(node);
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            visit(child, types, out);
        }
    }
    let mut out = Vec::new();
    visit(root, types, &mut out);
    out
}

/// The text between a node's byte offsets.
pub fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    let start = node.start_byte().min(source.len());
    let end = node.end_byte().min(source.len());
    if start <= end && source.is_char_boundary(start) && source.is_char_boundary(end) {
        &source[start..end]
    } else {
        ""
    }
}

pub fn child_by_field<'a>(node: Node<'a>, field: &str) -> Option<Node<'a>> {
    node.child_by_field_name(field)
}

pub fn named_child_zero<'a>(node: Node<'a>) -> Option<Node<'a>> {
    named_child_nodes(node).into_iter().next()
}

pub fn start_utf16(node: Node<'_>, source: &str) -> usize {
    utf16_offset(source, node.start_byte())
}

pub fn end_utf16(node: Node<'_>, source: &str) -> usize {
    utf16_offset(source, node.end_byte())
}

/// Calls and constructions keyed by the offset where their callee starts, the location a symbol usage reports.
pub fn calls_by_callee<'a>(
    root: Node<'a>,
    source: &str,
    types: &[&str],
) -> BTreeMap<usize, Vec<Node<'a>>> {
    let mut calls: BTreeMap<usize, Vec<Node<'a>>> = BTreeMap::new();
    for node in descendants_of_type(root, types) {
        let Some(callee) =
            child_by_field(node, "function").or_else(|| child_by_field(node, "constructor"))
        else {
            continue;
        };
        calls
            .entry(start_utf16(callee, source))
            .or_default()
            .push(node);
    }
    calls
}
