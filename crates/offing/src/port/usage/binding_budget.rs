//! Port of `src/usage/binding-budget.ts`.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::port::usage::imports::Binding;

/// Shared ceiling for tree-sitter usage analysis so one generated file cannot exhaust the heap.
pub const MAXIMUM_IMPORT_BINDINGS: usize = 1_024;

/// One variable alias capture: `local` or `pattern` aliases `value`.
pub struct AliasCapture<'tree> {
    pub local: Option<String>,
    pub pattern: Option<Node<'tree>>,
    pub value: Node<'tree>,
}

/// Collects import bindings, alias captures, and callees with a ceiling on distinct bindings.
pub struct BindingBudget<'tree> {
    pub bindings: Vec<Binding>,
    pub aliases: Vec<AliasCapture<'tree>>,
    pub callees: Vec<Node<'tree>>,
    seen_bindings: HashSet<(String, String, String)>,
    pub capped: bool,
}

impl Default for BindingBudget<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'tree> BindingBudget<'tree> {
    pub fn new() -> Self {
        Self {
            bindings: Vec::new(),
            aliases: Vec::new(),
            callees: Vec::new(),
            seen_bindings: HashSet::new(),
            capped: false,
        }
    }

    pub fn add_binding(&mut self, binding: Binding) -> bool {
        let key = (
            binding.module.clone(),
            binding.local.clone(),
            binding.imported.clone(),
        );
        if self.seen_bindings.contains(&key) {
            return false;
        }
        if self.bindings.len() >= MAXIMUM_IMPORT_BINDINGS {
            self.capped = true;
            return false;
        }
        self.seen_bindings.insert(key);
        self.bindings.push(binding);
        true
    }

    pub fn add_alias(&mut self, alias: AliasCapture<'tree>) {
        self.aliases.push(alias);
    }

    pub fn add_callee(&mut self, node: Node<'tree>) {
        self.callees.push(node);
    }
}

/// One human-readable skip line for a file whose usage analysis hit a budget.
pub fn usage_analysis_skip(path: &str) -> String {
    format!(
        "{path}: usage analysis capped so a minified or generated file cannot exhaust memory; import and call matches in this file may be incomplete"
    )
}

/// Appends the skip line when analysis was capped and the caller wants skips recorded.
pub fn note_capped_usage(skips: Option<&mut Vec<String>>, path: &str, capped: Option<bool>) {
    if capped == Some(true)
        && let Some(skips) = skips
    {
        skips.push(usage_analysis_skip(path));
    }
}
