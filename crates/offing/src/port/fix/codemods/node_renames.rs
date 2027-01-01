//! Port of `src/fix/codemods/node-renames.ts`.

use std::collections::BTreeMap;

use indexmap::{IndexMap, IndexSet};
use tree_sitter::Node;

use crate::port::fix::codemods::shared::ast::{
    calls_by_callee, child_by_field, descendants_of_type, end_utf16, named_child_nodes, node_text,
    start_utf16,
};
use crate::port::fix::codemods::shared::edits::{Edit, TrackedPatch, patch_for, utf16_offset};
use crate::port::fix::codemods::shared::javascript::{
    normalize_module, optional_call, required_module, unquote,
};
use crate::port::fix::codemods::shared::plan::{
    decline_all, group_by_path, plan_each_file, sort_targets,
};
use crate::port::fix::codemods::shared::source::{locate, offset_of, read_parseable_file};
use crate::port::fix::codemods::shared::targets::{
    UsageTarget, analyze_targets, synthetic_finding,
};
use crate::port::required::{CoreResult, js_trim};
use crate::port::usage::support::split_lines;
use crate::port::usage::tree_sitter::parse_source;
use crate::types::{
    Confidence, FilePatch, Finding, ScanResult, Severity, SourceLanguage, SourceLocation,
    SourceUsage, SourceUsageKind, UsageMatcher,
};

#[derive(Clone, Debug)]
struct Rename {
    id: &'static str,
    module: &'static str,
    from: &'static str,
    to: &'static str,
    title: &'static str,
    severity: Severity,
}

fn symbol_matcher(language: SourceLanguage, module: &str, symbol: &str) -> UsageMatcher {
    UsageMatcher::Symbol {
        language,
        module: Some(module.to_owned()),
        symbol: symbol.to_owned(),
        shape: velella_ebb::types::domain::SymbolShape::Call,
        option: None,
        argument: None,
        replacement: None,
    }
}

/// Node.js source is JavaScript or TypeScript, so every rename needs one call matcher per language.
pub fn call_matchers(module: &str, symbol: &str) -> Vec<UsageMatcher> {
    vec![
        symbol_matcher(SourceLanguage::Javascript, module, symbol),
        symbol_matcher(SourceLanguage::Typescript, module, symbol),
    ]
}

fn renames() -> Vec<Rename> {
    vec![
        Rename {
            id: "nodejs.symbol.os.tmpdir",
            module: "os",
            from: "tmpDir",
            to: "tmpdir",
            title: "Os.tmpDir has been removed",
            severity: Severity::High,
        },
        Rename {
            id: "nodejs.symbol.path.makelong",
            module: "path",
            from: "_makeLong",
            to: "toNamespacedPath",
            title: "Path._makeLong is deprecated",
            severity: Severity::Low,
        },
        Rename {
            id: "nodejs.symbol.async-hooks.currentid",
            module: "async_hooks",
            from: "currentId",
            to: "executionAsyncId",
            title: "Async_hooks.currentId has been removed",
            severity: Severity::High,
        },
        Rename {
            id: "nodejs.symbol.async-hooks.triggerid",
            module: "async_hooks",
            from: "triggerId",
            to: "triggerAsyncId",
            title: "Async_hooks.triggerId has been removed",
            severity: Severity::High,
        },
        Rename {
            id: "nodejs.symbol.crypto.hash",
            module: "crypto",
            from: "Hash",
            to: "createHash",
            title: "The crypto.Hash constructor is deprecated",
            severity: Severity::Medium,
        },
        Rename {
            id: "nodejs.symbol.crypto.hmac",
            module: "crypto",
            from: "Hmac",
            to: "createHmac",
            title: "The crypto.Hmac constructor is deprecated",
            severity: Severity::Medium,
        },
    ]
}

fn modules() -> Vec<&'static str> {
    let mut seen = IndexSet::new();
    let mut out = Vec::new();
    for rename in renames() {
        if seen.insert(rename.module) {
            out.push(rename.module);
        }
    }
    out
}

fn rename_matchers(rename: &Rename) -> Vec<UsageMatcher> {
    call_matchers(rename.module, rename.from)
}

type Target = UsageTarget<Rename>;

/// Rewrites the exact Node.js API renames in a call's member name.
pub fn plan(result: &ScanResult) -> CoreResult<Vec<FilePatch>> {
    Ok(plan_with_refuse(result, &mut |_, _| {})?
        .into_iter()
        .map(TrackedPatch::into_patch)
        .collect())
}

pub fn plan_with_refuse(
    result: &ScanResult,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Vec<TrackedPatch>> {
    let rules = renames();
    let module_list = modules();
    let extra_contracts: Vec<crate::types::SourceUsageContract> = module_list
        .iter()
        .map(|module| crate::types::SourceUsageContract {
            id: format!("import:{module}"),
            matchers: vec![
                UsageMatcher::Import {
                    language: SourceLanguage::Javascript,
                    module: (*module).to_owned(),
                },
                UsageMatcher::Import {
                    language: SourceLanguage::Typescript,
                    module: (*module).to_owned(),
                },
                UsageMatcher::Import {
                    language: SourceLanguage::Javascript,
                    module: format!("node:{module}"),
                },
                UsageMatcher::Import {
                    language: SourceLanguage::Typescript,
                    module: format!("node:{module}"),
                },
            ],
        })
        .collect();
    let analysis = analyze_targets(
        result,
        &rules,
        |rule| rule.id.to_owned(),
        rename_matchers,
        |rule| format!("symbol:{}", rule.id),
        |rule, usage| synthetic_finding(rule.id, rule.title, rule.severity, usage, true),
        extra_contracts,
    )?;
    let mut import_paths: IndexSet<String> = IndexSet::new();
    for module in &module_list {
        if let Some(usages) = analysis.contracts.get(&format!("import:{module}")) {
            for usage in usages {
                import_paths.insert(usage.location.path.clone());
            }
        }
    }
    let mut by_path = group_by_path(&analysis.targets);
    for path in &import_paths {
        by_path.entry(path.clone()).or_default();
    }
    plan_each_file(&by_path, |path, file_targets| {
        plan_path(
            &result.root,
            path,
            file_targets,
            import_paths.contains(path),
            refuse,
        )
    })
}

fn plan_path(
    repository_root: &str,
    path: &str,
    file_targets: &[Target],
    has_import_path: bool,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Option<TrackedPatch>> {
    let language = language_for(path, file_targets);
    let (source, grammar) = match read_parseable_file(repository_root, path, language) {
        Ok(value) => value,
        Err(reason) => {
            decline_all(file_targets, refuse, &reason);
            return Ok(None);
        }
    };
    let Some(tree) = parse_source(grammar, &source, None)? else {
        decline_all(file_targets, refuse, "The source file could not be parsed.");
        return Ok(None);
    };
    let root = tree.root_node();
    let edits = edits_for(file_targets, root, &source, refuse);
    let patch = patch_for(path, &source, &edits, false);
    if has_import_path {
        refuse_computed_access(path, root, &source, refuse);
    }
    Ok(patch)
}

fn edits_for(
    file_targets: &[Target],
    root: Node<'_>,
    source: &str,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Vec<Edit> {
    let calls = calls_by_callee(root, source, &["call_expression", "new_expression"]);
    let mut edits = Vec::new();
    for target in sort_targets(file_targets, |candidate| candidate.rule.id.to_owned()) {
        match rewrite_for(&target, &calls, source) {
            Ok(edit) => edits.push(edit),
            Err(reason) => refuse(&target.finding, &reason),
        }
    }
    edits
}

fn language_for(path: &str, targets: &[Target]) -> SourceLanguage {
    if let Some(target) = targets.first() {
        return if target.usage.language == SourceLanguage::Typescript {
            SourceLanguage::Typescript
        } else {
            SourceLanguage::Javascript
        };
    }
    let lower = path.to_lowercase();
    if [".ts", ".tsx", ".mts", ".cts"]
        .iter()
        .any(|extension| lower.ends_with(extension))
    {
        SourceLanguage::Typescript
    } else {
        SourceLanguage::Javascript
    }
}

fn rewrite_for(
    target: &Target,
    calls: &BTreeMap<usize, Vec<Node<'_>>>,
    source: &str,
) -> Result<Edit, String> {
    let usage = &target.usage;
    let rename = &target.rule;
    let (Some(line), Some(column)) = (usage.location.line, usage.location.column) else {
        return Err("The usage has no line and column to rewrite.".to_owned());
    };
    let offset = offset_of(source, line, column);
    if offset == -1 {
        return Err("The reported line and column are not in the source file.".to_owned());
    }
    let Some(candidates) = calls.get(&(offset as usize)) else {
        return Err(format!(
            "No `{}.{}` call is at the reported location.",
            rename.module, rename.from
        ));
    };
    for call in candidates {
        if call.kind() == "new_expression" {
            return Err(format!(
                "The usage constructs `{}.{}`; only a direct call is renamed.",
                rename.module, rename.from
            ));
        }
        let Some(callee) = child_by_field(*call, "function") else {
            continue;
        };
        if optional_call(*call, callee, source) {
            return Err(
                "The call is optional (`?.`), so renaming the member would change when it runs."
                    .to_owned(),
            );
        }
        if callee.kind() == "member_expression" {
            let Some(property) = child_by_field(callee, "property") else {
                continue;
            };
            if property.kind() != "property_identifier"
                || node_text(property, source) != rename.from
            {
                continue;
            }
            return Ok(Edit::new(
                start_utf16(property, source),
                end_utf16(property, source),
                rename.to,
            ));
        }
        if callee.kind() == "identifier" {
            return Err(format!(
                "The call goes through the local binding `{}`, not a member access; renaming only the call would leave the import or alias unchanged.",
                node_text(callee, source)
            ));
        }
        return Err(format!(
            "The call at the reported location is not a direct member access to `{}.{}`.",
            rename.module, rename.from
        ));
    }
    Err(format!(
        "The call at the reported location is not a direct member access to `{}.{}`.",
        rename.module, rename.from
    ))
}

/// A computed member access is not a usage the analysis can report, so it is refused in files that import the module.
pub fn refuse_computed_access(
    path: &str,
    root: Node<'_>,
    source: &str,
    refuse: &mut dyn FnMut(&Finding, &str),
) {
    let bindings = module_bindings(root, source);
    if bindings.is_empty() {
        return;
    }
    let lines = split_lines(source);
    for node in descendants_of_type(root, &["subscript_expression"]) {
        let Some(call) = node.parent() else {
            continue;
        };
        if call.kind() != "call_expression" {
            continue;
        }
        if child_by_field(call, "function").is_none_or(|function| function.id() != node.id()) {
            continue;
        }
        let Some(object) = child_by_field(node, "object") else {
            continue;
        };
        let Some(index) = child_by_field(node, "index") else {
            continue;
        };
        if index.kind() != "string" {
            continue;
        }
        let Some(module) = module_of(object, &bindings, source) else {
            continue;
        };
        let index_text = unquote(node_text(index, source));
        let Some(rename) = renames()
            .into_iter()
            .find(|candidate| candidate.module == module && candidate.from == index_text)
        else {
            continue;
        };
        let (line, column) = locate(source, start_utf16(object, source));
        let usage = SourceUsage {
            kind: SourceUsageKind::Symbol,
            language: language_for(path, &[]),
            symbol: format!("{}.{}", rename.module, rename.from),
            location: SourceLocation {
                path: path.to_owned(),
                line: Some(line),
                column: Some(column),
                json_pointer: None,
            },
            excerpt: lines
                .get((line as usize).wrapping_sub(1))
                .map(|line| js_trim(line).to_owned())
                .unwrap_or_default(),
        };
        let finding = synthetic_finding(rename.id, rename.title, rename.severity, &usage, true);
        refuse(
            &finding,
            "The member is accessed with a computed key, so renaming only the member name is not exact.",
        );
    }
}

/// The local names a file binds to one of the modules, from `import`, `import * as`, and `require`.
pub fn module_bindings(root: Node<'_>, source: &str) -> IndexMap<String, String> {
    let mut bindings = IndexMap::new();
    for statement in descendants_of_type(root, &["import_statement"]) {
        let module_node = child_by_field(statement, "source").or_else(|| {
            named_child_nodes(statement)
                .into_iter()
                .find(|child| child.kind() == "string")
        });
        let clause = named_child_nodes(statement)
            .into_iter()
            .find(|child| child.kind() == "import_clause");
        let (Some(module_node), Some(clause)) = (module_node, clause) else {
            continue;
        };
        let module = normalize_module(&unquote(node_text(module_node, source)));
        for child in named_child_nodes(clause) {
            if child.kind() == "identifier" {
                bindings.insert(node_text(child, source).to_owned(), module.clone());
            } else if child.kind() == "namespace_import"
                && let Some(local) = named_child_nodes(child)
                    .into_iter()
                    .find(|candidate| candidate.kind() == "identifier")
            {
                bindings.insert(node_text(local, source).to_owned(), module.clone());
            }
        }
    }
    for declarator in descendants_of_type(root, &["variable_declarator"]) {
        let Some(name) = child_by_field(declarator, "name") else {
            continue;
        };
        if name.kind() != "identifier" {
            continue;
        }
        if let Some(module) = required_module(child_by_field(declarator, "value"), source) {
            bindings.insert(node_text(name, source).to_owned(), module);
        }
    }
    bindings
}

/// The module an expression reads from: a bound name, an inline `require`, or one wrapped in type syntax.
pub fn module_of(
    node: Node<'_>,
    bindings: &IndexMap<String, String>,
    source: &str,
) -> Option<String> {
    if node.kind() == "identifier" {
        return bindings.get(node_text(node, source)).cloned();
    }
    if matches!(
        node.kind(),
        "parenthesized_expression"
            | "non_null_expression"
            | "as_expression"
            | "satisfies_expression"
    ) {
        let inner = node.named_child(0)?;
        return module_of(inner, bindings, source);
    }
    required_module(Some(node), source)
}

#[allow(dead_code)]
fn utf16_offset_of(node: Node<'_>, source: &str) -> usize {
    utf16_offset(source, node.start_byte())
}

#[allow(dead_code)]
fn confidence_exact() -> Confidence {
    Confidence::Exact
}
