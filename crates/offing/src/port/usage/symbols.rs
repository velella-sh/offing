//! Port of `src/usage/symbols.ts`.

use std::collections::HashSet;

use serde::Serialize;
use tree_sitter::Node;
use velella_ebb::types::domain::SymbolShape;

use crate::port::required::{CoreResult, js_number};
use crate::port::usage::imports::Binding;
use crate::types::{
    SourceLanguage, SourceLocation, SourceUsage, SourceUsageContract, SourceUsageKind, UsageMatcher,
};

/// Key under which an analyzer records a Python positional argument in [`SymbolOccurrence::options`].
pub const POSITIONAL_KEY: &str = "#positional";

/// A name an import binds in a file: the module, the local name, and what of the module the name stands for.
pub type SymbolBinding = Binding;

/// One use of a dotted name in a file, as the analyzers read it from the syntax tree.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SymbolOccurrenceRole {
    Call,
    Construct,
    Reference,
}

/// One occurrence of a dotted name, as reported to the symbol matchers.
#[derive(Clone, Debug)]
pub struct SymbolOccurrence<'tree> {
    /// First identifier of the name, where the usage is reported.
    pub head: Node<'tree>,
    pub path: Vec<String>,
    pub role: SymbolOccurrenceRole,
    /// For calls and constructions: the option entries passed at each argument position.
    pub options: Option<Vec<Vec<(String, Node<'tree>)>>>,
}

fn is_root_name(name: &str) -> bool {
    name == "*" || name == "default"
}

/// Removes a leading `node:` from a module specifier.
pub fn without_node_prefix(module: &str) -> String {
    module.strip_prefix("node:").unwrap_or(module).to_owned()
}

/// True when a binding's module is the matcher's module, treating `node:fs` and `fs` as the same module.
pub fn same_module(language: SourceLanguage, bound: &SymbolBinding, module: &str) -> bool {
    if language == SourceLanguage::Python {
        return bound.module == module;
    }
    without_node_prefix(&bound.module) == without_node_prefix(module)
}

/// The symbol path an occurrence denotes for one matcher, or `None` when it does not come from the matcher's module.
pub fn resolve(
    matcher: &UsageMatcher,
    occurrence: &SymbolOccurrence,
    bindings: &[SymbolBinding],
) -> CoreResult<Option<String>> {
    let UsageMatcher::Symbol {
        language, module, ..
    } = matcher
    else {
        return Ok(None);
    };
    let Some(head) = occurrence.path.first() else {
        return Ok(None);
    };
    let rest = &occurrence.path[1..];
    let Some(module) = module else {
        // A global or builtin: the name must not be one the file imported or aliased.
        if bindings.iter().any(|binding| binding.local == *head) {
            return Ok(None);
        }
        return Ok(Some(occurrence.path.join(".")));
    };
    for binding in bindings {
        if binding.local != *head {
            continue;
        }
        if *language == SourceLanguage::Python {
            let parts: Vec<&str> = module.split('.').collect();
            // `import a.b` binds `a`, and `a.b.name` reads `name` from module a.b.
            if binding.imported == "*"
                && binding.module.as_str() == module.as_str()
                && parts.len() > 1
                && head.as_str() == parts[0]
            {
                let tail = &parts[1..];
                if tail
                    .iter()
                    .enumerate()
                    .all(|(index, part)| rest.get(index).map(String::as_str) == Some(*part))
                {
                    return Ok(Some(rest[tail.len()..].join(".")));
                }
                continue;
            }
            // `from a import b` binds `b` to module a.b.
            if binding.imported != "*"
                && format!("{}.{}", binding.module, binding.imported) == *module
            {
                return Ok(Some(rest.join(".")));
            }
        }
        if !same_module(*language, binding, module) {
            continue;
        }
        if is_root_name(&binding.imported) {
            return Ok(Some(rest.join(".")));
        }
        let mut path = Vec::with_capacity(1 + rest.len());
        path.push(binding.imported.clone());
        path.extend(rest.iter().cloned());
        return Ok(Some(path.join(".")));
    }
    Ok(None)
}

struct ReportedSymbol<'tree> {
    node: Node<'tree>,
    symbol: String,
}

/// Evaluates symbol matchers over the occurrences of one file.
pub fn symbol_usages(
    matchers: &[UsageMatcher],
    occurrences: &[SymbolOccurrence],
    bindings: &[SymbolBinding],
    describe: &mut dyn FnMut(Node) -> CoreResult<(SourceLocation, String)>,
    language: SourceLanguage,
) -> CoreResult<Vec<SourceUsage>> {
    let mut usages = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for matcher in matchers {
        let UsageMatcher::Symbol { module, symbol, .. } = matcher else {
            continue;
        };
        let name = match module {
            Some(module) => format!("{module}.{symbol}"),
            None => symbol.clone(),
        };
        for occurrence in occurrences {
            if resolve(matcher, occurrence, bindings)?.as_deref() != Some(symbol.as_str()) {
                continue;
            }
            let Some(reported) = reported_node(matcher, occurrence, &name) else {
                continue;
            };
            let (location, excerpt) = describe(reported.node)?;
            let line = location
                .line
                .map(js_number)
                .unwrap_or_else(|| "undefined".to_owned());
            let column = location
                .column
                .map(js_number)
                .unwrap_or_else(|| "undefined".to_owned());
            let key = format!("{line}:{column}:{}", reported.symbol);
            if !seen.insert(key) {
                continue;
            }
            usages.push(SourceUsage {
                kind: SourceUsageKind::Symbol,
                language,
                symbol: reported.symbol,
                location,
                excerpt,
            });
        }
    }
    Ok(usages)
}

/// The node a matched occurrence is reported at, and the symbol it is reported as.
fn reported_node<'tree>(
    matcher: &UsageMatcher,
    occurrence: &SymbolOccurrence<'tree>,
    name: &str,
) -> Option<ReportedSymbol<'tree>> {
    let UsageMatcher::Symbol { shape, .. } = matcher else {
        return None;
    };
    if *shape == SymbolShape::Option {
        return option_node(matcher, occurrence, name);
    }
    let role = match shape {
        SymbolShape::Reference => SymbolOccurrenceRole::Reference,
        SymbolShape::Call => SymbolOccurrenceRole::Call,
        SymbolShape::Construct => SymbolOccurrenceRole::Construct,
        _ => return None,
    };
    if occurrence.role == role {
        Some(ReportedSymbol {
            node: occurrence.head,
            symbol: name.to_owned(),
        })
    } else {
        None
    }
}

/// An option is reported at the option's name inside the call's options, as `name(option)`.
fn option_node<'tree>(
    matcher: &UsageMatcher,
    occurrence: &SymbolOccurrence<'tree>,
    name: &str,
) -> Option<ReportedSymbol<'tree>> {
    let UsageMatcher::Symbol {
        language,
        option,
        argument,
        ..
    } = matcher
    else {
        return None;
    };
    let option = option.as_deref()?;
    if occurrence.role == SymbolOccurrenceRole::Reference {
        return None;
    }
    let options = occurrence.options.as_deref().unwrap_or(&[]);
    let found = if *language == SourceLanguage::Python {
        python_option(options, option, *argument)
    } else {
        let index = argument.unwrap_or(options.len() as i64 - 1);
        usize::try_from(index)
            .ok()
            .and_then(|index| options.get(index))
            .and_then(|entries| find_option(entries, option))
    };
    found.map(|node| ReportedSymbol {
        node,
        symbol: format!("{name}({option})"),
    })
}

fn find_option<'tree>(entries: &[(String, Node<'tree>)], name: &str) -> Option<Node<'tree>> {
    entries
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, node)| *node)
}

/// A Python option is a keyword argument anywhere in the call, or a positional argument at the declared position.
fn python_option<'tree>(
    options: &[Vec<(String, Node<'tree>)>],
    name: &str,
    position: Option<i64>,
) -> Option<Node<'tree>> {
    for entries in options {
        if let Some(found) = find_option(entries, name) {
            return Some(found);
        }
    }
    let position = position?;
    let index = usize::try_from(position).ok()?;
    options
        .get(index)
        .and_then(|entries| find_option(entries, POSITIONAL_KEY))
}

/// The symbol matchers of one contract for one language.
pub fn symbol_matchers_for(
    contract: &SourceUsageContract,
    language: SourceLanguage,
) -> Vec<UsageMatcher> {
    contract
        .matchers
        .iter()
        .filter(|matcher| {
            matches!(
                matcher,
                UsageMatcher::Symbol { language: matcher_language, .. }
                    if *matcher_language == language
            )
        })
        .cloned()
        .collect()
}

/// Whether any contract has a reference matcher for `language`, so the analyzer must collect bare names.
pub fn wants_references(contracts: &[SourceUsageContract], language: SourceLanguage) -> bool {
    contracts.iter().any(|contract| {
        symbol_matchers_for(contract, language)
            .iter()
            .any(|matcher| {
                matches!(
                    matcher,
                    UsageMatcher::Symbol {
                        shape: SymbolShape::Reference,
                        ..
                    }
                )
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::usage::tree_sitter::{Grammar, parse_source};

    fn occurrence<'tree>(
        node: Node<'tree>,
        path: &[&str],
        role: SymbolOccurrenceRole,
    ) -> SymbolOccurrence<'tree> {
        SymbolOccurrence {
            head: node,
            path: path.iter().map(|part| (*part).to_owned()).collect(),
            role,
            options: None,
        }
    }

    fn symbol_matcher(
        language: SourceLanguage,
        module: Option<&str>,
        symbol: &str,
        shape: SymbolShape,
    ) -> UsageMatcher {
        UsageMatcher::Symbol {
            language,
            module: module.map(str::to_owned),
            symbol: symbol.to_owned(),
            shape,
            option: None,
            argument: None,
            replacement: None,
        }
    }

    #[test]
    fn normalizes_node_prefixes_and_matches_modules() {
        assert_eq!(without_node_prefix("node:fs"), "fs");
        assert_eq!(without_node_prefix("fs"), "fs");
        let bound = SymbolBinding {
            module: "node:fs".to_owned(),
            local: "fs".to_owned(),
            imported: "default".to_owned(),
        };
        assert!(same_module(SourceLanguage::Javascript, &bound, "fs"));
        assert!(!same_module(SourceLanguage::Python, &bound, "fs"));
    }

    #[test]
    fn resolves_globals_and_import_bindings() {
        let tree = parse_source(Grammar::Javascript, "foo", None)
            .unwrap()
            .unwrap();
        let head = tree.root_node();
        let global = symbol_matcher(
            SourceLanguage::Javascript,
            None,
            "foo",
            SymbolShape::Reference,
        );
        let path = occurrence(head, &["foo"], SymbolOccurrenceRole::Reference);
        assert_eq!(
            resolve(&global, &path, &[]).unwrap().as_deref(),
            Some("foo")
        );
        let shadow = SymbolBinding {
            module: "pkg".to_owned(),
            local: "foo".to_owned(),
            imported: "foo".to_owned(),
        };
        assert_eq!(resolve(&global, &path, &[shadow]).unwrap(), None);

        let matcher = symbol_matcher(
            SourceLanguage::Javascript,
            Some("fs"),
            "readFile",
            SymbolShape::Call,
        );
        let bound = SymbolBinding {
            module: "node:fs".to_owned(),
            local: "fs".to_owned(),
            imported: "*".to_owned(),
        };
        let call = occurrence(head, &["fs", "readFile"], SymbolOccurrenceRole::Call);
        assert_eq!(
            resolve(&matcher, &call, std::slice::from_ref(&bound))
                .unwrap()
                .as_deref(),
            Some("readFile")
        );
    }

    #[test]
    fn resolves_python_dotted_and_from_imports() {
        let tree = parse_source(Grammar::Python, "x = 1\n", None)
            .unwrap()
            .unwrap();
        let head = tree.root_node();
        let dotted = symbol_matcher(
            SourceLanguage::Python,
            Some("a.b"),
            "name",
            SymbolShape::Call,
        );
        let binding = SymbolBinding {
            module: "a.b".to_owned(),
            local: "a".to_owned(),
            imported: "*".to_owned(),
        };
        let path = occurrence(head, &["a", "b", "name"], SymbolOccurrenceRole::Call);
        assert_eq!(
            resolve(&dotted, &path, std::slice::from_ref(&binding))
                .unwrap()
                .as_deref(),
            Some("name")
        );

        let from_import = symbol_matcher(
            SourceLanguage::Python,
            Some("a.b"),
            "run",
            SymbolShape::Call,
        );
        let binding = SymbolBinding {
            module: "a".to_owned(),
            local: "b".to_owned(),
            imported: "b".to_owned(),
        };
        let path = occurrence(head, &["b", "run"], SymbolOccurrenceRole::Call);
        assert_eq!(
            resolve(&from_import, &path, std::slice::from_ref(&binding))
                .unwrap()
                .as_deref(),
            Some("run")
        );
    }

    #[test]
    fn filters_symbol_matchers_and_reference_wants() {
        let contract = SourceUsageContract {
            id: "c".to_owned(),
            matchers: vec![
                symbol_matcher(
                    SourceLanguage::Javascript,
                    Some("m"),
                    "a",
                    SymbolShape::Call,
                ),
                symbol_matcher(
                    SourceLanguage::Javascript,
                    Some("m"),
                    "b",
                    SymbolShape::Reference,
                ),
                symbol_matcher(
                    SourceLanguage::Python,
                    Some("m"),
                    "c",
                    SymbolShape::Reference,
                ),
            ],
        };
        assert_eq!(
            symbol_matchers_for(&contract, SourceLanguage::Javascript).len(),
            2
        );
        assert!(wants_references(
            std::slice::from_ref(&contract),
            SourceLanguage::Javascript
        ));
        assert!(!wants_references(
            std::slice::from_ref(&contract),
            SourceLanguage::Typescript
        ));
    }
}
