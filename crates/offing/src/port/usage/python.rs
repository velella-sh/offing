//! Port of `src/usage/python.ts`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use serde_json::{Map, Value};
use tree_sitter::{Node, Query, QueryCapture, QueryCursor, StreamingIterator};
use velella_ebb::types::domain::SymbolShape;

use crate::port::required::{CoreResult, JsError, required};
use crate::port::usage::binding_budget::{AliasCapture, BindingBudget};
use crate::port::usage::imports::Binding;
use crate::port::usage::symbols::{
    POSITIONAL_KEY, SymbolOccurrence, SymbolOccurrenceRole, symbol_matchers_for, symbol_usages,
    wants_references,
};
use crate::port::usage::tree_sitter::{Grammar, load_query, parse_source, utf16_offset};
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

struct ModuleReference<'tree> {
    module: String,
    node: Node<'tree>,
}

struct PythonIndex<'tree> {
    references: IndexMap<usize, ModuleReference<'tree>>,
    class_candidates: Vec<Node<'tree>>,
}

struct PythonScope<'tree, 'source> {
    source: &'source str,
    context: UsageContext,
    references: IndexMap<usize, ModuleReference<'tree>>,
    bindings: Vec<Binding>,
    callees: Vec<Node<'tree>>,
    testcase_class_ids: HashSet<usize>,
    occurrences: Vec<SymbolOccurrence<'tree>>,
}

fn node_text<'source>(node: Node, source: &'source str) -> CoreResult<&'source str> {
    node.utf8_text(source.as_bytes())
        .map_err(|error| JsError::error(format!("invalid UTF-8 in source: {error}")))
}

fn utf16_start(node: Node, source: &str) -> f64 {
    utf16_offset(source, node.start_byte()) as f64
}

/// `get = requests.get` and `session = requests` rebind an imported symbol under a new name.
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
            let (local, value) = {
                let alias = &budget.aliases[index];
                (alias.local.clone(), alias.value)
            };
            let Some(chain) = chain_of(value, source)? else {
                continue;
            };
            let Some(local) = local else {
                continue;
            };
            if local.is_empty() {
                continue;
            }
            let rest = &chain.path[1..];
            let matching: Vec<Binding> = budget
                .bindings
                .iter()
                .filter(|binding| binding.local == chain.path[0])
                .cloned()
                .collect();
            for binding in matching {
                changed = budget.add_binding(Binding {
                    module: binding.module.clone(),
                    local: local.clone(),
                    imported: symbol_path(&binding, rest),
                }) || changed;
            }
        }
        if !changed || budget.capped {
            break;
        }
    }
    Ok(())
}

/// `a`, `a.b.c`, and `(a).b` as a head identifier plus attribute names.
fn chain_of<'tree>(node: Node<'tree>, source: &str) -> CoreResult<Option<Chain<'tree>>> {
    match node.kind() {
        "identifier" => Ok(Some(Chain {
            head: node,
            path: vec![node_text(node, source)?.to_owned()],
        })),
        "attribute" => {
            let Some(object) = node.child_by_field_name("object") else {
                return Ok(None);
            };
            let Some(attribute) = node.child_by_field_name("attribute") else {
                return Ok(None);
            };
            if attribute.kind() != "identifier" {
                return Ok(None);
            }
            let Some(inner) = chain_of(object, source)? else {
                return Ok(None);
            };
            let mut path = inner.path;
            path.push(node_text(attribute, source)?.to_owned());
            Ok(Some(Chain {
                head: inner.head,
                path,
            }))
        }
        "parenthesized_expression" => {
            let Some(inner) = node.named_child(0) else {
                return Ok(None);
            };
            chain_of(inner, source)
        }
        _ => Ok(None),
    }
}

/// The symbol a binding denotes once `rest` has been read from it, such as `get` for `requests.get`.
fn symbol_path(binding: &Binding, rest: &[String]) -> String {
    if binding.imported == "*" {
        if rest.is_empty() {
            "*".to_owned()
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

/// What each argument of a call offers an option check: keyword names with their nodes, or the positional marker.
fn argument_options<'tree>(
    args: Option<Node<'tree>>,
    source: &str,
) -> CoreResult<Vec<Vec<(String, Node<'tree>)>>> {
    let Some(args) = args else {
        return Ok(Vec::new());
    };
    let mut options = Vec::new();
    let mut cursor = args.walk();
    for argument in args.named_children(&mut cursor) {
        let entries = if argument.kind() == "keyword_argument" {
            match argument.child_by_field_name("name") {
                Some(name) => vec![(node_text(name, source)?.to_owned(), name)],
                None => Vec::new(),
            }
        } else {
            vec![(POSITIONAL_KEY.to_owned(), argument)]
        };
        options.push(entries);
    }
    Ok(options)
}

/// Positions where an identifier or attribute names something rather than uses it.
fn names_a_declaration(node: Node) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if matches!(
        parent.kind(),
        "function_definition"
            | "class_definition"
            | "keyword_argument"
            | "default_parameter"
            | "typed_parameter"
            | "typed_default_parameter"
    ) && parent
        .child_by_field_name("name")
        .is_some_and(|name| name.id() == node.id())
    {
        return true;
    }
    if parent.kind() == "attribute"
        && parent
            .child_by_field_name("attribute")
            .is_some_and(|attribute| attribute.id() == node.id())
    {
        return true;
    }
    if matches!(
        parent.kind(),
        "assignment" | "augmented_assignment" | "for_statement" | "for_in_clause"
    ) && parent
        .child_by_field_name("left")
        .is_some_and(|left| left.id() == node.id())
    {
        return true;
    }
    matches!(
        parent.kind(),
        "dotted_name"
            | "aliased_import"
            | "import_statement"
            | "import_from_statement"
            | "parameters"
            | "lambda_parameters"
            | "as_pattern"
            | "list_splat_pattern"
            | "dictionary_splat_pattern"
            | "global_statement"
            | "nonlocal_statement"
    )
}

/// A module matches itself and its submodules, as in the regex scanner.
fn module_matches(actual: &str, expected: &str) -> bool {
    actual == expected
        || actual
            .strip_prefix(expected)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// The import bindings one matched import statement contributes.
fn import_bindings<'tree>(
    captured: &HashMap<String, Node<'tree>>,
    module: &str,
    source: &str,
) -> CoreResult<Vec<Binding>> {
    let dotted = captured.get("binding.dotted").copied();
    let name = captured.get("binding.name").copied();
    let alias = match captured.get("binding.alias").copied() {
        Some(node) => Some(node_text(node, source)?.to_owned()),
        None => None,
    };
    if dotted.is_some() {
        let first = required(module.split('.').next(), "module name")?;
        return Ok(vec![Binding {
            module: module.to_owned(),
            local: first.to_owned(),
            imported: "*".to_owned(),
        }]);
    }
    if let Some(name) = name {
        let imported = node_text(name, source)?.to_owned();
        let local = alias.unwrap_or_else(|| imported.clone());
        return Ok(vec![Binding {
            module: module.to_owned(),
            local,
            imported,
        }]);
    }
    if let Some(alias) = alias
        && !alias.is_empty()
    {
        return Ok(vec![Binding {
            module: module.to_owned(),
            local: alias,
            imported: "*".to_owned(),
        }]);
    }
    Ok(Vec::new())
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

/// Records what each query match contributes to the budget, module references, and test case candidates.
fn index_matches<'tree>(
    query: &Query,
    root: Node<'tree>,
    budget: &mut BindingBudget<'tree>,
    source: &str,
) -> CoreResult<PythonIndex<'tree>> {
    let mut references = IndexMap::new();
    let mut class_candidates = Vec::new();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, root, source.as_bytes());
    let capture_names = query.capture_names();
    while let Some(matched) = matches.next() {
        let captured = captured_nodes(matched.captures(), capture_names);
        let module_node = captured.get("module").copied();
        let alias_value = captured.get("alias.value").copied();
        let alias_local = captured.get("alias.local").copied();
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
        } else if let (Some(alias_value), Some(alias_local)) = (alias_value, alias_local) {
            let local = node_text(alias_local, source)?.to_owned();
            budget.add_alias(AliasCapture {
                local: Some(local),
                pattern: None,
                value: alias_value,
            });
        } else {
            if let Some(callee) = captured.get("callee").copied() {
                budget.add_callee(callee);
            }
            if let Some(testcase_class) = captured.get("testcase.class").copied() {
                class_candidates.push(testcase_class);
            }
        }
    }
    Ok(PythonIndex {
        references,
        class_candidates,
    })
}

fn is_callee_or_receiver(node: Node) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let field = match parent.kind() {
        "attribute" => "object",
        "call" => "function",
        _ => return false,
    };
    parent
        .child_by_field_name(field)
        .is_some_and(|child| child.id() == node.id())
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

/// Every call and (when `wants_references`) bare name in the file.
fn python_occurrences<'tree>(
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
        used.insert(callee.id());
        occurrences.push(SymbolOccurrence {
            head: chain.head,
            path: chain.path,
            role: SymbolOccurrenceRole::Call,
            options: Some(argument_options(
                call.child_by_field_name("arguments"),
                source,
            )?),
        });
    }
    if !wants_references {
        return Ok(occurrences);
    }
    let mut candidates = Vec::new();
    collect_descendants(root, &["identifier", "attribute"], &mut candidates);
    for node in candidates {
        if used.contains(&node.id()) || names_a_declaration(node) || is_callee_or_receiver(node) {
            continue;
        }
        let Some(chain) = chain_of(node, source)? else {
            continue;
        };
        occurrences.push(SymbolOccurrence {
            head: chain.head,
            path: chain.path,
            role: SymbolOccurrenceRole::Reference,
            options: None,
        });
    }
    Ok(occurrences)
}

/// Reports each import statement that names the matcher's module or one of its submodules.
fn import_usages(module: &str, scope: &PythonScope, usages: &mut UsageList) -> CoreResult<()> {
    for reference in scope.references.values() {
        if !module_matches(&reference.module, module) {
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

/// Whether a call's target path is one the matcher asks for: the module itself (`default`), or a dotted symbol.
fn is_call_target(target: &str, binding: &Binding, symbol: &str, rest: &[String]) -> bool {
    if target == "default" {
        (binding.imported == "*" || binding.imported == "default") && rest.is_empty()
    } else {
        symbol == target
    }
}

/// Reports each call whose callee reads from a binding of the matcher's module and names one of its targets.
fn call_usages(
    matcher: &UsageMatcher,
    scope: &PythonScope,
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
        .filter(|binding| module_matches(&binding.module, module))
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

/// Reports a call by name on any receiver inside a unittest.TestCase subclass, at the method name.
fn method_usages(
    matcher: &UsageMatcher,
    scope: &PythonScope,
    usages: &mut UsageList,
) -> CoreResult<()> {
    let UsageMatcher::Symbol { module, symbol, .. } = matcher else {
        return Ok(());
    };
    for &callee in &scope.callees {
        if callee.kind() != "attribute" {
            continue;
        }
        let Some(attribute) = callee.child_by_field_name("attribute") else {
            continue;
        };
        if node_text(attribute, scope.source)? != symbol.as_str() {
            continue;
        }
        if !is_inside_testcase_class(callee, &scope.testcase_class_ids) {
            continue;
        }
        let reported = match module {
            Some(module) => format!("{module}.{symbol}"),
            None => symbol.clone(),
        };
        usages.add(usage_at(
            &scope.context,
            SourceUsageKind::Symbol,
            &reported,
            utf16_start(attribute, scope.source),
        )?);
    }
    Ok(())
}

/// The usages one contract's matchers find in the file, in source order.
fn contract_usages(
    contract: &SourceUsageContract,
    scope: &PythonScope,
) -> CoreResult<Vec<SourceUsage>> {
    let mut usages = UsageList::new();
    for matcher in &contract.matchers {
        match matcher {
            UsageMatcher::Import {
                language: SourceLanguage::Python,
                module,
            } => {
                import_usages(module, scope, &mut usages)?;
            }
            UsageMatcher::Call {
                language: SourceLanguage::Python,
                ..
            } => {
                call_usages(matcher, scope, &mut usages)?;
            }
            _ => {}
        }
    }
    let symbols = symbol_matchers_for(contract, SourceLanguage::Python);
    let named: Vec<UsageMatcher> = symbols
        .iter()
        .filter(|matcher| {
            !matches!(
                matcher,
                UsageMatcher::Symbol {
                    shape: SymbolShape::Method,
                    ..
                }
            )
        })
        .cloned()
        .collect();
    if !named.is_empty() {
        let context = &scope.context;
        let source = scope.source;
        let mut describe = |node: Node| -> CoreResult<(SourceLocation, String)> {
            describe_at(context, utf16_start(node, source))
        };
        let found = symbol_usages(
            &named,
            &scope.occurrences,
            &scope.bindings,
            &mut describe,
            SourceLanguage::Python,
        )?;
        for usage in found {
            usages.add(usage);
        }
    }
    for matcher in symbols.iter().filter(|matcher| {
        matches!(
            matcher,
            UsageMatcher::Symbol {
                shape: SymbolShape::Method,
                ..
            }
        )
    }) {
        method_usages(matcher, scope, &mut usages)?;
    }
    Ok(usages.sorted())
}

fn is_inside_testcase_class(node: Node, testcase_class_ids: &HashSet<usize>) -> bool {
    let mut current = node.parent();
    while let Some(current_node) = current {
        if current_node.kind() == "class_definition" {
            return testcase_class_ids.contains(&current_node.id());
        }
        current = current_node.parent();
    }
    false
}

fn is_testcase_class(node: Node, bindings: &[Binding], source: &str) -> CoreResult<bool> {
    let Some(superclasses) = node.child_by_field_name("superclasses") else {
        return Ok(false);
    };
    let mut cursor = superclasses.walk();
    for base in superclasses.named_children(&mut cursor) {
        if is_testcase_base(base, bindings, source)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A base is TestCase, an alias of it, or `unittest.TestCase` reached through the unittest module name.
fn is_testcase_base(node: Node, bindings: &[Binding], source: &str) -> CoreResult<bool> {
    if node.kind() == "identifier" {
        let text = node_text(node, source)?;
        return Ok(bindings.iter().any(|binding| {
            binding.local == text
                && module_matches(&binding.module, "unittest")
                && binding.imported == "TestCase"
        }));
    }
    if node.kind() != "attribute" {
        return Ok(false);
    }
    let Some(chain) = chain_of(node, source)? else {
        return Ok(false);
    };
    if chain.path.last().map(String::as_str) != Some("TestCase") {
        return Ok(false);
    }
    let head = &chain.path[0];
    Ok(bindings.iter().any(|binding| {
        binding.local == *head
            && module_matches(&binding.module, "unittest")
            && binding.imported == "*"
    }))
}

fn testcase_class_ids(
    candidates: &[Node],
    bindings: &[Binding],
    source: &str,
) -> CoreResult<HashSet<usize>> {
    let mut ids = HashSet::new();
    for &candidate in candidates {
        if is_testcase_class(candidate, bindings, source)? {
            ids.insert(candidate.id());
        }
    }
    Ok(ids)
}

/// Entry point for the package-detector boundary (`PythonSourceFile` JSON to `PythonUsageMap` JSON).
pub fn analyze_python_file(
    file: &Value,
    contracts: &[SourceUsageContract],
) -> CoreResult<Option<Value>> {
    let path = file.get("path").and_then(Value::as_str).unwrap_or("");
    let source = file.get("source").and_then(Value::as_str).unwrap_or("");
    let Some(parsed) = analyze_python_source(path, source, contracts)? else {
        return Ok(None);
    };
    let mut map = Map::new();
    for (id, usages) in parsed.by_contract {
        let value =
            serde_json::to_value(usages).map_err(|error| JsError::error(error.to_string()))?;
        map.insert(id, value);
    }
    if parsed.analysis_capped {
        map.insert("analysisCapped".to_owned(), Value::Bool(true));
    }
    Ok(Some(Value::Object(map)))
}

/// Finds import and call usages in one Python file with the tree-sitter queries.
pub fn analyze_python_source(
    path: &str,
    source: &str,
    contracts: &[SourceUsageContract],
) -> CoreResult<Option<ParsedUsages>> {
    let Some(tree) = parse_source(Grammar::Python, source, None)? else {
        return Ok(None);
    };
    let query = load_query(Grammar::Python, &["python".to_owned()])?;
    let root = tree.root_node();
    let mut budget = BindingBudget::new();
    let index = index_matches(&query, root, &mut budget, source)?;
    rebind_imported_aliases(&mut budget, source)?;

    let with_references = wants_references(contracts, SourceLanguage::Python);
    let needs_occurrences = contracts.iter().any(|contract| {
        symbol_matchers_for(contract, SourceLanguage::Python)
            .iter()
            .any(|matcher| {
                matches!(
                    matcher,
                    UsageMatcher::Symbol { shape, .. } if *shape != SymbolShape::Method
                )
            })
    });
    let testcase_class_ids = testcase_class_ids(&index.class_candidates, &budget.bindings, source)?;
    let occurrences = if needs_occurrences {
        python_occurrences(root, &budget.callees, with_references, source)?
    } else {
        Vec::new()
    };

    let context = UsageContext::new(path, SourceLanguage::Python, source)?;
    let analysis_capped = budget.capped;
    let scope = PythonScope {
        source,
        context,
        references: index.references,
        bindings: budget.bindings.clone(),
        callees: budget.callees.clone(),
        testcase_class_ids,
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

    fn import_matcher(module: &str) -> UsageMatcher {
        UsageMatcher::Import {
            language: SourceLanguage::Python,
            module: module.to_owned(),
        }
    }

    fn call_matcher(module: &str, targets: &[&str]) -> UsageMatcher {
        UsageMatcher::Call {
            language: SourceLanguage::Python,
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
            language: SourceLanguage::Python,
            module: module.map(str::to_owned),
            symbol: symbol.to_owned(),
            shape,
            option: option.map(str::to_owned),
            argument,
            replacement: None,
        }
    }

    fn run(source: &str, contracts: &[SourceUsageContract]) -> ParsedUsages {
        analyze_python_source("src/file.py", source, contracts)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn finds_imports_and_rebound_alias_calls() {
        let source = concat!(
            "import requests\n",
            "get = requests.get\n",
            "get(\"https://example.test\")\n",
        );
        let contract = SourceUsageContract {
            id: "c".to_owned(),
            matchers: vec![
                import_matcher("requests"),
                call_matcher("requests", &["get"]),
            ],
        };
        let parsed = run(source, std::slice::from_ref(&contract));
        let usages = parsed.by_contract.get("c").unwrap();
        assert_eq!(usages.len(), 2);
        assert_eq!(usages[0].kind, SourceUsageKind::Import);
        assert_eq!(usages[0].symbol, "requests");
        assert_eq!(usages[0].location.line, Some(1.0));
        assert_eq!(usages[0].location.column, Some(8.0));
        assert_eq!(usages[1].kind, SourceUsageKind::Call);
        assert_eq!(usages[1].symbol, "requests.get");
        assert_eq!(usages[1].location.line, Some(3.0));
        assert_eq!(usages[1].location.column, Some(1.0));
    }

    #[test]
    fn reports_keyword_and_positional_options_with_utf16_columns() {
        let source = concat!(
            "from pkg import call\n",
            "value = \"é😀\"; call(bad=1)\n",
            "call(\n",
            "    \"p\",\n",
            "    \"q\",\n",
            ")\n",
        );
        let keyword = SourceUsageContract {
            id: "keyword".to_owned(),
            matchers: vec![symbol_matcher(
                Some("pkg"),
                "call",
                SymbolShape::Option,
                Some("bad"),
                None,
            )],
        };
        let positional = SourceUsageContract {
            id: "positional".to_owned(),
            matchers: vec![symbol_matcher(
                Some("pkg"),
                "call",
                SymbolShape::Option,
                Some("legacy"),
                Some(1),
            )],
        };
        let parsed = run(source, &[keyword, positional]);
        let keyword_usages = parsed.by_contract.get("keyword").unwrap();
        assert_eq!(keyword_usages.len(), 1);
        assert_eq!(keyword_usages[0].symbol, "pkg.call(bad)");
        let line2_start = source.find("value").unwrap();
        let bad = line2_start + source[line2_start..].find("bad").unwrap();
        let expected_column = source[line2_start..bad].encode_utf16().count() as f64 + 1.0;
        assert_eq!(keyword_usages[0].location.line, Some(2.0));
        assert_eq!(keyword_usages[0].location.column, Some(expected_column));
        assert_eq!(keyword_usages[0].excerpt, "value = \"é😀\"; call(bad=1)");

        let positional_usages = parsed.by_contract.get("positional").unwrap();
        assert_eq!(positional_usages.len(), 1);
        assert_eq!(positional_usages[0].symbol, "pkg.call(legacy)");
        assert_eq!(positional_usages[0].location.line, Some(5.0));
        assert_eq!(positional_usages[0].location.column, Some(5.0));
        assert_eq!(positional_usages[0].excerpt, "\"q\",");
    }

    #[test]
    fn reports_method_calls_only_inside_testcase_subclasses() {
        let source = concat!(
            "import unittest\n",
            "from unittest import TestCase as Base\n",
            "\n",
            "class Suite(unittest.TestCase):\n",
            "    def test_it(self):\n",
            "        self.assertEqual(1, 1)\n",
            "\n",
            "class Other(Base):\n",
            "    def test_other(self):\n",
            "        self.assertEqual(3, 3)\n",
            "\n",
            "class Plain:\n",
            "    def run(self):\n",
            "        self.assertEqual(4, 4)\n",
        );
        let plain = SourceUsageContract {
            id: "plain".to_owned(),
            matchers: vec![symbol_matcher(
                None,
                "assertEqual",
                SymbolShape::Method,
                None,
                None,
            )],
        };
        let prefixed = SourceUsageContract {
            id: "prefixed".to_owned(),
            matchers: vec![symbol_matcher(
                Some("py"),
                "assertEqual",
                SymbolShape::Method,
                None,
                None,
            )],
        };
        let parsed = run(source, &[plain, prefixed]);
        let usages = parsed.by_contract.get("plain").unwrap();
        assert_eq!(usages.len(), 2);
        assert_eq!(usages[0].kind, SourceUsageKind::Symbol);
        assert_eq!(usages[0].symbol, "assertEqual");
        assert_eq!(usages[0].location.line, Some(6.0));
        assert_eq!(usages[0].location.column, Some(14.0));
        assert_eq!(usages[1].location.line, Some(10.0));
        assert_eq!(usages[1].location.column, Some(14.0));
        let prefixed_usages = parsed.by_contract.get("prefixed").unwrap();
        assert_eq!(prefixed_usages.len(), 2);
        assert_eq!(prefixed_usages[0].symbol, "py.assertEqual");
    }

    #[test]
    fn reports_global_calls_only_when_not_bound() {
        let source = concat!("import json\n", "json.loads(\"{}\")\n", "parse(\"{}\")\n",);
        let shadowed = SourceUsageContract {
            id: "shadowed".to_owned(),
            matchers: vec![symbol_matcher(None, "loads", SymbolShape::Call, None, None)],
        };
        let global = SourceUsageContract {
            id: "global".to_owned(),
            matchers: vec![symbol_matcher(None, "parse", SymbolShape::Call, None, None)],
        };
        let parsed = run(source, &[shadowed, global]);
        assert!(parsed.by_contract.get("shadowed").unwrap().is_empty());
        let usages = parsed.by_contract.get("global").unwrap();
        assert_eq!(usages.len(), 1);
        assert_eq!(usages[0].symbol, "parse");
        assert_eq!(usages[0].location.line, Some(3.0));
        assert_eq!(usages[0].location.column, Some(1.0));
    }
}
