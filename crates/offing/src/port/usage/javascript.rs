//! Port of `src/usage/javascript.ts`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use tree_sitter::{Node, Query, QueryCapture, QueryCursor, StreamingIterator};

use crate::port::required::{CoreResult, JsError, required};
use crate::port::usage::binding_budget::{AliasCapture, BindingBudget};
use crate::port::usage::imports::Binding;
use crate::port::usage::symbols::{
    SymbolOccurrence, SymbolOccurrenceRole, symbol_matchers_for, symbol_usages, wants_references,
};
use crate::port::usage::tree_sitter::{
    Grammar, grammar_for, load_query, parse_source, utf16_offset,
};
use crate::port::usage::usage_results::{
    ParsedUsages, UsageContext, UsageList, describe_at, usage_at,
};
use crate::types::{
    SourceLanguage, SourceLocation, SourceUsage, SourceUsageContract, SourceUsageKind, UsageMatcher,
};

struct Chain<'tree> {
    head: Node<'tree>,
    path: Vec<String>,
}

struct PatternEntry {
    key: String,
    local: String,
}

struct ModuleReference<'tree> {
    module: String,
    node: Node<'tree>,
}

struct JavaScriptScope<'tree, 'source> {
    language: SourceLanguage,
    source: &'source str,
    context: UsageContext,
    references: IndexMap<usize, ModuleReference<'tree>>,
    bindings: Vec<Binding>,
    callees: Vec<Node<'tree>>,
    occurrences: Vec<SymbolOccurrence<'tree>>,
}

fn node_text<'source>(node: Node, source: &'source str) -> CoreResult<&'source str> {
    node.utf8_text(source.as_bytes())
        .map_err(|error| JsError::error(format!("invalid UTF-8 in source: {error}")))
}

fn utf16_start(node: Node, source: &str) -> f64 {
    utf16_offset(source, node.start_byte()) as f64
}

fn is_root_name(name: &str) -> bool {
    name == "*" || name == "default"
}

/// `a`, `a.b.c`, `a?.b`, `(a as T).b`, and `a!.b` as a head identifier plus property names.
fn chain_of<'tree>(node: Node<'tree>, source: &str) -> CoreResult<Option<Chain<'tree>>> {
    match node.kind() {
        "identifier" => Ok(Some(Chain {
            head: node,
            path: vec![node_text(node, source)?.to_owned()],
        })),
        "member_expression" => {
            let Some(object) = node.child_by_field_name("object") else {
                return Ok(None);
            };
            let Some(property) = node.child_by_field_name("property") else {
                return Ok(None);
            };
            if property.kind() != "property_identifier" {
                return Ok(None);
            }
            let Some(inner) = chain_of(object, source)? else {
                return Ok(None);
            };
            let mut path = inner.path;
            path.push(node_text(property, source)?.to_owned());
            Ok(Some(Chain {
                head: inner.head,
                path,
            }))
        }
        "parenthesized_expression"
        | "non_null_expression"
        | "as_expression"
        | "satisfies_expression" => {
            let Some(inner) = node.named_child(0) else {
                return Ok(None);
            };
            chain_of(inner, source)
        }
        _ => Ok(None),
    }
}

/// Entries of `{ a, b: c, d = 1 }` as the property they read and the local name they bind.
fn pattern_entries(pattern: Node, source: &str) -> CoreResult<Vec<PatternEntry>> {
    let mut entries = Vec::new();
    let mut cursor = pattern.walk();
    for child in pattern.named_children(&mut cursor) {
        match child.kind() {
            "shorthand_property_identifier_pattern" => {
                let text = node_text(child, source)?.to_owned();
                entries.push(PatternEntry {
                    key: text.clone(),
                    local: text,
                });
            }
            "object_assignment_pattern" => {
                if let Some(left) = child.child_by_field_name("left") {
                    let text = node_text(left, source)?.to_owned();
                    entries.push(PatternEntry {
                        key: text.clone(),
                        local: text,
                    });
                }
            }
            "pair_pattern" => {
                let key = child.child_by_field_name("key");
                let mut value = child.child_by_field_name("value");
                if value.is_some_and(|node| node.kind() == "assignment_pattern") {
                    value = value.and_then(|node| node.child_by_field_name("left"));
                }
                if let (Some(key), Some(value)) = (key, value)
                    && key.kind() == "property_identifier"
                    && value.kind() == "identifier"
                {
                    entries.push(PatternEntry {
                        key: node_text(key, source)?.to_owned(),
                        local: node_text(value, source)?.to_owned(),
                    });
                }
            }
            _ => {}
        }
    }
    Ok(entries)
}

/// The symbol a binding denotes once `rest` has been read from it, such as `get` for `request.get`.
fn symbol_path(binding: &Binding, rest: &[String]) -> String {
    if is_root_name(&binding.imported) {
        if rest.is_empty() {
            binding.imported.clone()
        } else {
            rest.join(".")
        }
    } else {
        let mut parts = Vec::with_capacity(1 + rest.len());
        parts.push(binding.imported.clone());
        parts.extend(rest.iter().cloned());
        parts.join(".")
    }
}

fn strip_quotes(text: &str) -> String {
    let mut result = text;
    if result.starts_with('"') || result.starts_with('\'') {
        result = &result[1..];
    }
    if result.ends_with('"') || result.ends_with('\'') {
        result = &result[..result.len() - 1];
    }
    result.to_owned()
}

fn set_option<'tree>(options: &mut Vec<(String, Node<'tree>)>, key: String, node: Node<'tree>) {
    if let Some(entry) = options.iter_mut().find(|(existing, _)| *existing == key) {
        entry.1 = node;
    } else {
        options.push((key, node));
    }
}

/// Property names of an object literal argument, each with the node of its name.
fn object_options<'tree>(
    argument: Node<'tree>,
    source: &str,
) -> CoreResult<Vec<(String, Node<'tree>)>> {
    let mut options = Vec::new();
    if argument.kind() != "object" {
        return Ok(options);
    }
    let mut cursor = argument.walk();
    for child in argument.named_children(&mut cursor) {
        match child.kind() {
            "shorthand_property_identifier" => {
                let key = node_text(child, source)?.to_owned();
                set_option(&mut options, key, child);
            }
            "pair" => {
                if let Some(key) = child.child_by_field_name("key") {
                    let key_text = node_text(key, source)?;
                    set_option(&mut options, strip_quotes(key_text), key);
                }
            }
            _ => {}
        }
    }
    Ok(options)
}

/// Positions where an identifier or member expression names something rather than uses it.
fn names_a_declaration(node: Node) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if matches!(
        parent.kind(),
        "variable_declarator"
            | "function_declaration"
            | "class_declaration"
            | "method_definition"
            | "assignment_pattern"
            | "pair_pattern"
    ) {
        let named = parent
            .child_by_field_name("name")
            .or_else(|| parent.child_by_field_name("left"));
        if named.is_some_and(|named| named.id() == node.id()) {
            return true;
        }
    }
    matches!(
        parent.kind(),
        "formal_parameters"
            | "required_parameter"
            | "optional_parameter"
            | "rest_pattern"
            | "import_specifier"
            | "import_clause"
            | "namespace_import"
            | "export_specifier"
            | "object_pattern"
            | "array_pattern"
            | "labeled_statement"
            | "type_annotation"
    )
}

/// The property of `const a = require("m").a`; its query rule always captures `@binding.property` too.
fn bound_property_name<'tree>(
    captured: &HashMap<String, Node<'tree>>,
    source: &str,
) -> CoreResult<String> {
    let node = required(captured.get("binding.property").copied(), "bound property")?;
    Ok(node_text(node, source)?.to_owned())
}

fn parameter_binds(parameter: Option<Node>, name: &str, source: &str) -> CoreResult<bool> {
    let Some(parameter) = parameter else {
        return Ok(false);
    };
    if parameter.kind() == "identifier" {
        return Ok(node_text(parameter, source)? == name);
    }
    let binding = parameter
        .child_by_field_name("pattern")
        .or_else(|| parameter.child_by_field_name("left"));
    let Some(binding) = binding else {
        return Ok(false);
    };
    Ok(binding.kind() == "identifier" && node_text(binding, source)? == name)
}

fn shadowed_by_parameter(head: Node, source: &str) -> CoreResult<bool> {
    let name = node_text(head, source)?.to_owned();
    let mut scope = head.parent();
    while let Some(current) = scope {
        if parameter_binds(current.child_by_field_name("parameter"), &name, source)? {
            return Ok(true);
        }
        if let Some(parameters) = current.child_by_field_name("parameters") {
            let mut cursor = parameters.walk();
            for parameter in parameters.named_children(&mut cursor) {
                if parameter_binds(Some(parameter), &name, source)? {
                    return Ok(true);
                }
            }
        }
        scope = current.parent();
    }
    Ok(false)
}

fn collect_descendants<'tree>(root: Node<'tree>, kinds: &[&str], out: &mut Vec<Node<'tree>>) {
    let mut cursor = root.walk();
    if !cursor.goto_first_child() {
        return;
    }
    loop {
        let node = cursor.node();
        if kinds.contains(&node.kind()) {
            out.push(node);
        }
        collect_descendants(node, kinds, out);
        if !cursor.goto_next_sibling() {
            break;
        }
    }
}

fn names_a_callee_or_receiver_field(kind: &str) -> Option<&'static str> {
    match kind {
        "member_expression" => Some("object"),
        "call_expression" => Some("function"),
        "new_expression" => Some("constructor"),
        _ => None,
    }
}

fn is_callee_or_receiver(node: Node) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let Some(field) = names_a_callee_or_receiver_field(parent.kind()) else {
        return false;
    };
    parent
        .child_by_field_name(field)
        .is_some_and(|child| child.id() == node.id())
}

/// Every call, construction, and (when `wants_references`) bare name in the file.
fn java_script_occurrences<'tree>(
    root: Node<'tree>,
    callees: &[Node<'tree>],
    wants_references: bool,
    source: &str,
) -> CoreResult<Vec<SymbolOccurrence<'tree>>> {
    let mut occurrences = Vec::new();
    let mut used: HashSet<usize> = HashSet::new();
    for &callee in callees {
        let Some(chain) = chain_of(callee, source)? else {
            continue;
        };
        let Some(call) = callee.parent() else {
            continue;
        };
        if shadowed_by_parameter(chain.head, source)? {
            continue;
        }
        used.insert(callee.id());
        let options = match call.child_by_field_name("arguments") {
            Some(args) => {
                let mut options = Vec::new();
                let mut cursor = args.walk();
                for argument in args.named_children(&mut cursor) {
                    options.push(object_options(argument, source)?);
                }
                options
            }
            None => Vec::new(),
        };
        occurrences.push(SymbolOccurrence {
            head: chain.head,
            path: chain.path,
            role: if call.kind() == "new_expression" {
                SymbolOccurrenceRole::Construct
            } else {
                SymbolOccurrenceRole::Call
            },
            options: Some(options),
        });
    }
    if !wants_references {
        return Ok(occurrences);
    }
    let mut candidates = Vec::new();
    collect_descendants(root, &["identifier", "member_expression"], &mut candidates);
    for node in candidates {
        if used.contains(&node.id()) || names_a_declaration(node) || is_callee_or_receiver(node) {
            continue;
        }
        let Some(chain) = chain_of(node, source)? else {
            continue;
        };
        if shadowed_by_parameter(chain.head, source)? {
            continue;
        }
        occurrences.push(SymbolOccurrence {
            head: chain.head,
            path: chain.path,
            role: SymbolOccurrenceRole::Reference,
            options: None,
        });
    }
    Ok(occurrences)
}

/// `const get = request.get` and `const { post } = request` rebind an imported symbol under a new name.
fn rebind_imported_aliases<'tree>(
    budget: &mut BindingBudget<'tree>,
    source: &str,
) -> CoreResult<()> {
    for _ in 0..4 {
        let mut changed = false;
        let alias_count = budget.aliases.len();
        for index in 0..alias_count {
            if budget.capped {
                break;
            }
            let (local, pattern, value) = {
                let alias = &budget.aliases[index];
                (alias.local.clone(), alias.pattern, alias.value)
            };
            let Some(chain) = chain_of(value, source)? else {
                continue;
            };
            let rest = &chain.path[1..];
            let matching: Vec<Binding> = budget
                .bindings
                .iter()
                .filter(|binding| binding.local == chain.path[0])
                .cloned()
                .collect();
            for binding in matching {
                if let Some(local) = &local {
                    changed = budget.add_binding(Binding {
                        module: binding.module.clone(),
                        local: local.clone(),
                        imported: symbol_path(&binding, rest),
                    }) || changed;
                } else if let Some(pattern) = pattern {
                    for entry in pattern_entries(pattern, source)? {
                        let mut path = rest.to_vec();
                        path.push(entry.key);
                        changed = budget.add_binding(Binding {
                            module: binding.module.clone(),
                            local: entry.local,
                            imported: symbol_path(&binding, &path),
                        }) || changed;
                    }
                }
            }
        }
        if !changed || budget.capped {
            break;
        }
    }
    Ok(())
}

/// The import bindings one matched import statement contributes, in the order the query captures them.
fn import_bindings<'tree>(
    captured: &HashMap<String, Node<'tree>>,
    module: &str,
    source: &str,
) -> CoreResult<Vec<Binding>> {
    let mut bindings = Vec::new();
    let default_binding = captured.get("binding.default").copied();
    let namespace = captured.get("binding.namespace").copied();
    let name = captured.get("binding.name").copied();
    let pattern = captured.get("binding.pattern").copied();
    let member = captured.get("binding.member").copied();
    if let Some(default_binding) = default_binding {
        bindings.push(Binding {
            module: module.to_owned(),
            local: node_text(default_binding, source)?.to_owned(),
            imported: "default".to_owned(),
        });
    }
    if let Some(namespace) = namespace {
        bindings.push(Binding {
            module: module.to_owned(),
            local: node_text(namespace, source)?.to_owned(),
            imported: "*".to_owned(),
        });
    }
    if let Some(name) = name {
        let imported = strip_quotes(node_text(name, source)?);
        let local = match captured.get("binding.alias").copied() {
            Some(alias) => node_text(alias, source)?.to_owned(),
            None => imported.clone(),
        };
        bindings.push(Binding {
            module: module.to_owned(),
            local,
            imported,
        });
    }
    if let Some(pattern) = pattern {
        for entry in pattern_entries(pattern, source)? {
            bindings.push(Binding {
                module: module.to_owned(),
                local: entry.local,
                imported: entry.key,
            });
        }
    }
    if let Some(member) = member {
        bindings.push(Binding {
            module: module.to_owned(),
            local: node_text(member, source)?.to_owned(),
            imported: bound_property_name(captured, source)?,
        });
    }
    Ok(bindings)
}

fn captured_nodes<'tree>(
    captures: &[QueryCapture<'tree>],
    capture_names: &[&str],
) -> HashMap<String, Node<'tree>> {
    let mut captured = HashMap::new();
    for capture in captures {
        let name = capture_names[capture.index as usize];
        captured.insert(name.to_owned(), capture.node);
    }
    captured
}

/// Records what each query match contributes to the budget and the module references it names.
fn index_matches<'tree>(
    query: &Query,
    root: Node<'tree>,
    budget: &mut BindingBudget<'tree>,
    source: &str,
) -> CoreResult<IndexMap<usize, ModuleReference<'tree>>> {
    let mut references = IndexMap::new();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, root, source.as_bytes());
    let capture_names = query.capture_names();
    while let Some(matched) = matches.next() {
        let captured = captured_nodes(matched.captures(), capture_names);
        let module_node = captured.get("module").copied();
        let alias_value = captured.get("alias.value").copied();
        let callee = captured.get("callee").copied();
        if let Some(module_node) = module_node {
            let module = node_text(module_node, source)?.to_owned();
            let key = utf16_offset(source, module_node.start_byte());
            references.insert(
                key,
                ModuleReference {
                    module: module.clone(),
                    node: module_node,
                },
            );
            for binding in import_bindings(&captured, &module, source)? {
                budget.add_binding(binding);
            }
        } else if let Some(alias_value) = alias_value {
            let local = match captured.get("alias.local").copied() {
                Some(node) => Some(node_text(node, source)?.to_owned()),
                None => None,
            };
            let pattern = captured.get("alias.pattern").copied();
            budget.add_alias(AliasCapture {
                local,
                pattern,
                value: alias_value,
            });
        } else if let Some(callee) = callee {
            budget.add_callee(callee);
        }
    }
    Ok(references)
}

/// Reports each import statement that names the matcher's module.
fn import_usages(module: &str, scope: &JavaScriptScope, usages: &mut UsageList) -> CoreResult<()> {
    for reference in scope.references.values() {
        if reference.module != module {
            continue;
        }
        usages.add(usage_at(
            &scope.context,
            SourceUsageKind::Import,
            module,
            utf16_start(reference.node, scope.source),
        )?);
    }
    Ok(())
}

/// Whether a call's target path is one the matcher asks for.
fn is_call_target(target: &str, binding: &Binding, symbol: &str, rest: &[String]) -> bool {
    if target == "default" {
        is_root_name(&binding.imported) && rest.is_empty()
    } else {
        symbol == target
    }
}

/// Reports each call whose callee reads from a binding of the matcher's module and names one of its targets.
fn call_usages(
    matcher: &UsageMatcher,
    scope: &JavaScriptScope,
    usages: &mut UsageList,
) -> CoreResult<()> {
    let UsageMatcher::Call {
        module, targets, ..
    } = matcher
    else {
        return Ok(());
    };
    let matching: Vec<&Binding> = scope
        .bindings
        .iter()
        .filter(|binding| binding.module.as_str() == module.as_str())
        .collect();
    for &callee in &scope.callees {
        let Some(chain) = chain_of(callee, scope.source)? else {
            continue;
        };
        let rest = &chain.path[1..];
        for binding in &matching {
            if binding.local.as_str() != chain.path[0].as_str() {
                continue;
            }
            let symbol = symbol_path(binding, rest);
            for target in targets {
                if !is_call_target(target, binding, &symbol, rest) {
                    continue;
                }
                let reported = if target == "default" {
                    module.clone()
                } else {
                    format!("{module}.{target}")
                };
                usages.add(usage_at(
                    &scope.context,
                    SourceUsageKind::Call,
                    &reported,
                    utf16_start(chain.head, scope.source),
                )?);
            }
        }
    }
    Ok(())
}

/// The usages one contract's matchers find in the file, in source order.
fn contract_usages(
    contract: &SourceUsageContract,
    scope: &JavaScriptScope,
) -> CoreResult<Vec<SourceUsage>> {
    let mut usages = UsageList::new();
    let language = scope.language;
    for matcher in &contract.matchers {
        match matcher {
            UsageMatcher::Import {
                language: matcher_language,
                module,
            } if *matcher_language == language => {
                import_usages(module, scope, &mut usages)?;
            }
            UsageMatcher::Call {
                language: matcher_language,
                ..
            } if *matcher_language == language => {
                call_usages(matcher, scope, &mut usages)?;
            }
            _ => {}
        }
    }
    let symbols = symbol_matchers_for(contract, language);
    if !symbols.is_empty() {
        let context = &scope.context;
        let source = scope.source;
        let mut describe = |node: Node| -> CoreResult<(SourceLocation, String)> {
            describe_at(context, utf16_start(node, source))
        };
        let found = symbol_usages(
            &symbols,
            &scope.occurrences,
            &scope.bindings,
            &mut describe,
            language,
        )?;
        for usage in found {
            usages.add(usage);
        }
    }
    Ok(usages.sorted())
}

/// Finds import and call usages in one JavaScript or TypeScript file with the tree-sitter queries.
pub fn analyze_javascript_file(
    path: &str,
    language: SourceLanguage,
    source: &str,
    contracts: &[SourceUsageContract],
) -> CoreResult<Option<ParsedUsages>> {
    let Some(grammar) = grammar_for(&language, path)? else {
        return Ok(None);
    };
    let Some(tree) = parse_source(grammar, source, None)? else {
        return Ok(None);
    };
    let query_names: Vec<String> = if grammar == Grammar::Javascript {
        vec!["javascript".to_owned()]
    } else {
        vec!["javascript".to_owned(), "typescript".to_owned()]
    };
    let query = load_query(grammar, &query_names)?;
    let root = tree.root_node();
    let mut budget = BindingBudget::new();
    let references = index_matches(&query, root, &mut budget, source)?;
    rebind_imported_aliases(&mut budget, source)?;

    let with_references = wants_references(contracts, language);
    let needs_occurrences = contracts
        .iter()
        .any(|contract| !symbol_matchers_for(contract, language).is_empty());
    let occurrences = if needs_occurrences {
        java_script_occurrences(root, &budget.callees, with_references, source)?
    } else {
        Vec::new()
    };

    let context = UsageContext::new(path, language, source)?;
    let analysis_capped = budget.capped;
    let scope = JavaScriptScope {
        language,
        source,
        context,
        references,
        bindings: budget.bindings.clone(),
        callees: budget.callees.clone(),
        occurrences,
    };
    let mut by_contract = IndexMap::new();
    for contract in contracts {
        by_contract.insert(contract.id.clone(), contract_usages(contract, &scope)?);
    }
    Ok(Some(ParsedUsages {
        by_contract,
        analysis_capped,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use velella_ebb::types::domain::SymbolShape;

    fn import_matcher(module: &str) -> UsageMatcher {
        UsageMatcher::Import {
            language: SourceLanguage::Javascript,
            module: module.to_owned(),
        }
    }

    fn call_matcher(module: &str, targets: &[&str]) -> UsageMatcher {
        UsageMatcher::Call {
            language: SourceLanguage::Javascript,
            module: module.to_owned(),
            targets: targets.iter().map(|target| (*target).to_owned()).collect(),
        }
    }

    fn symbol_matcher(
        module: Option<&str>,
        symbol: &str,
        shape: SymbolShape,
        option: Option<&str>,
        argument: Option<i64>,
    ) -> UsageMatcher {
        UsageMatcher::Symbol {
            language: SourceLanguage::Javascript,
            module: module.map(str::to_owned),
            symbol: symbol.to_owned(),
            shape,
            option: option.map(str::to_owned),
            argument,
            replacement: None,
        }
    }

    fn run(source: &str, contracts: &[SourceUsageContract]) -> ParsedUsages {
        analyze_javascript_file("src/file.js", SourceLanguage::Javascript, source, contracts)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn finds_imports_and_rebound_alias_calls() {
        let source = concat!(
            "const request = require(\"request\");\n",
            "const get = request.get;\n",
            "const { post: send } = request;\n",
            "get(\"/a\");\n",
            "send(\"/b\", {});\n",
        );
        let contract = SourceUsageContract {
            id: "c".to_owned(),
            matchers: vec![
                import_matcher("request"),
                call_matcher("request", &["get", "post"]),
            ],
        };
        let parsed = run(source, std::slice::from_ref(&contract));
        let usages = parsed.by_contract.get("c").unwrap();
        assert_eq!(usages.len(), 3);
        assert_eq!(usages[0].kind, SourceUsageKind::Import);
        assert_eq!(usages[0].symbol, "request");
        assert_eq!(usages[0].location.line, Some(1.0));
        assert_eq!(usages[0].location.column, Some(26.0));
        assert_eq!(usages[1].kind, SourceUsageKind::Call);
        assert_eq!(usages[1].symbol, "request.get");
        assert_eq!(usages[1].location.line, Some(4.0));
        assert_eq!(usages[1].location.column, Some(1.0));
        assert_eq!(usages[1].excerpt, "get(\"/a\");");
        assert_eq!(usages[2].symbol, "request.post");
        assert_eq!(usages[2].location.line, Some(5.0));
    }

    #[test]
    fn reports_object_options_at_chosen_argument_with_utf16_columns() {
        let source = concat!(
            "import { deprecate } from \"pkg\";\n",
            "const x = \"é😀\"; deprecate({ old: 1 }, { other: 2 });\n",
            "deprecate({ other: 3 }, { old: 4 });\n",
        );
        let last_argument = SourceUsageContract {
            id: "last".to_owned(),
            matchers: vec![symbol_matcher(
                Some("pkg"),
                "deprecate",
                SymbolShape::Option,
                Some("old"),
                None,
            )],
        };
        let first_argument = SourceUsageContract {
            id: "first".to_owned(),
            matchers: vec![symbol_matcher(
                Some("pkg"),
                "deprecate",
                SymbolShape::Option,
                Some("old"),
                Some(0),
            )],
        };
        let parsed = run(source, &[last_argument, first_argument]);
        let last = parsed.by_contract.get("last").unwrap();
        assert_eq!(last.len(), 1);
        assert_eq!(last[0].kind, SourceUsageKind::Symbol);
        assert_eq!(last[0].symbol, "pkg.deprecate(old)");
        assert_eq!(last[0].location.line, Some(3.0));
        assert_eq!(last[0].location.column, Some(27.0));

        let first = parsed.by_contract.get("first").unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].symbol, "pkg.deprecate(old)");
        let line_start = source.find("const x =").unwrap();
        let byte = source.find("old").unwrap();
        let expected_column = (source[line_start..byte].encode_utf16().count() + 1) as f64;
        assert_eq!(first[0].location.line, Some(2.0));
        assert_eq!(first[0].location.column, Some(expected_column));
        assert_eq!(
            first[0].excerpt,
            "const x = \"é😀\"; deprecate({ old: 1 }, { other: 2 });"
        );
    }

    #[test]
    fn reports_global_symbols_only_when_not_bound() {
        let source = concat!("import { foo } from \"pkg\";\n", "foo();\n", "bar();\n",);
        let shadowed = SourceUsageContract {
            id: "shadowed".to_owned(),
            matchers: vec![symbol_matcher(None, "foo", SymbolShape::Call, None, None)],
        };
        let global = SourceUsageContract {
            id: "global".to_owned(),
            matchers: vec![
                symbol_matcher(None, "bar", SymbolShape::Call, None, None),
                symbol_matcher(None, "foo", SymbolShape::Call, None, None),
            ],
        };
        let parsed = run(source, &[shadowed, global]);
        assert!(parsed.by_contract.get("shadowed").unwrap().is_empty());
        let usages = parsed.by_contract.get("global").unwrap();
        assert_eq!(usages.len(), 1);
        assert_eq!(usages[0].symbol, "bar");
        assert_eq!(usages[0].location.line, Some(3.0));
        assert_eq!(usages[0].location.column, Some(1.0));
    }

    #[test]
    fn skips_calls_shadowed_by_parameters_and_reports_references_once() {
        let source = concat!(
            "import { lib } from \"pkg\";\n",
            "function run(lib) {\n",
            "  lib();\n",
            "}\n",
            "lib();\n",
            "const ref = lib;\n",
        );
        let call = SourceUsageContract {
            id: "call".to_owned(),
            matchers: vec![call_matcher("pkg", &["lib"])],
        };
        let reference = SourceUsageContract {
            id: "reference".to_owned(),
            matchers: vec![symbol_matcher(
                Some("pkg"),
                "lib",
                SymbolShape::Reference,
                None,
                None,
            )],
        };
        let parsed = run(source, &[call, reference]);
        let calls = parsed.by_contract.get("call").unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].symbol, "pkg.lib");
        assert_eq!(calls[0].location.line, Some(3.0));
        assert_eq!(calls[1].location.line, Some(5.0));
        let references = parsed.by_contract.get("reference").unwrap();
        assert_eq!(references.len(), 1);
        assert_eq!(references[0].symbol, "pkg.lib");
        assert_eq!(references[0].location.line, Some(6.0));
        assert_eq!(references[0].location.column, Some(13.0));
    }
}
