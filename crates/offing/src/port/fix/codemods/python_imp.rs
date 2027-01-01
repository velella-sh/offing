//! Port of `src/fix/codemods/python-imp.ts`.

use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

use indexmap::IndexSet;
use regex::Regex;
use tree_sitter::Node;

use crate::port::detectors::special_support::js_space_pattern;
use crate::port::fix::codemods::shared::ast::{
    calls_by_callee, child_by_field, descendants_of_type, end_utf16, named_child_nodes, node_text,
    start_utf16,
};
use crate::port::fix::codemods::shared::edits::{Edit, TrackedPatch, patch_for, utf16_len};
use crate::port::fix::codemods::shared::plan::{
    decline_all, group_by_path, plan_each_file, sort_targets,
};
use crate::port::fix::codemods::shared::source::{offset_of, read_repository_file};
use crate::port::fix::codemods::shared::targets::{
    UsageTarget, analyze_targets, synthetic_finding,
};
use crate::port::required::{CoreResult, required};
use crate::port::usage::tree_sitter::parse_source;
use crate::types::{FilePatch, Finding, ScanResult, Severity, SourceLanguage, UsageMatcher};

#[derive(Clone, Debug)]
struct Rule {
    id: &'static str,
    symbol: &'static str,
    title: &'static str,
    replacement: Option<&'static str>,
    whole_call: bool,
    module: Option<&'static str>,
    keywords: Vec<&'static str>,
    max_positional: Option<usize>,
    overflow_reason: Option<&'static str>,
    refusal: Option<&'static str>,
}

fn rules() -> Vec<Rule> {
    vec![
        Rule {
            id: "python.symbol.imp.reload",
            symbol: "reload",
            title: "Imp.reload has been removed",
            replacement: Some("importlib.reload"),
            whole_call: false,
            module: Some("importlib"),
            keywords: vec!["module"],
            max_positional: Some(1),
            overflow_reason: Some("`imp.reload` takes exactly one argument."),
            refusal: None,
        },
        Rule {
            id: "python.symbol.imp.new-module",
            symbol: "new_module",
            title: "Imp.new_module has been removed",
            replacement: Some("types.ModuleType"),
            whole_call: false,
            module: Some("types"),
            keywords: vec!["name", "doc"],
            max_positional: Some(1),
            overflow_reason: Some("`imp.new_module` takes exactly one argument."),
            refusal: None,
        },
        Rule {
            id: "python.symbol.imp.get-magic",
            symbol: "get_magic",
            title: "Imp.get_magic has been removed",
            replacement: Some("importlib.util.MAGIC_NUMBER"),
            whole_call: true,
            module: Some("importlib.util"),
            keywords: Vec::new(),
            max_positional: None,
            overflow_reason: None,
            refusal: None,
        },
        Rule {
            id: "python.symbol.imp.get-tag",
            symbol: "get_tag",
            title: "Imp.get_tag has been removed",
            replacement: Some("sys.implementation.cache_tag"),
            whole_call: true,
            module: Some("sys"),
            keywords: Vec::new(),
            max_positional: None,
            overflow_reason: None,
            refusal: None,
        },
        Rule {
            id: "python.symbol.imp.cache-from-source",
            symbol: "cache_from_source",
            title: "Imp.cache_from_source has been removed",
            replacement: Some("importlib.util.cache_from_source"),
            whole_call: false,
            module: Some("importlib.util"),
            keywords: vec!["path", "optimization", "debug_override"],
            max_positional: Some(1),
            overflow_reason: Some(
                "A second positional argument means `debug_override` in `imp` but `optimization` in `importlib.util`.",
            ),
            refusal: None,
        },
        Rule {
            id: "python.symbol.imp.source-from-cache",
            symbol: "source_from_cache",
            title: "Imp.source_from_cache has been removed",
            replacement: Some("importlib.util.source_from_cache"),
            whole_call: false,
            module: Some("importlib.util"),
            keywords: vec!["path"],
            max_positional: Some(1),
            overflow_reason: Some("`imp.source_from_cache` takes exactly one argument."),
            refusal: None,
        },
        Rule {
            id: "python.symbol.imp.find-module",
            symbol: "find_module",
            title: "Imp.find_module has been removed",
            replacement: None,
            whole_call: false,
            module: None,
            keywords: Vec::new(),
            max_positional: None,
            overflow_reason: None,
            refusal: Some(
                "No exact replacement exists for `imp.find_module`; `importlib.util.find_spec` returns a different shape.",
            ),
        },
        Rule {
            id: "python.symbol.imp.load-module",
            symbol: "load_module",
            title: "Imp.load_module has been removed",
            replacement: None,
            whole_call: false,
            module: None,
            keywords: Vec::new(),
            max_positional: None,
            overflow_reason: None,
            refusal: Some(
                "No exact replacement exists for `imp.load_module`; `importlib.import_module` loads an installed module, not a finder tuple.",
            ),
        },
        Rule {
            id: "python.symbol.imp.load-source",
            symbol: "load_source",
            title: "Imp.load_source has been removed",
            replacement: None,
            whole_call: false,
            module: None,
            keywords: Vec::new(),
            max_positional: None,
            overflow_reason: None,
            refusal: Some(
                "No exact replacement exists for `imp.load_source`; `importlib.machinery.SourceFileLoader` needs a spec and a module.",
            ),
        },
        Rule {
            id: "python.symbol.imp.get-suffixes",
            symbol: "get_suffixes",
            title: "Imp.get_suffixes has been removed",
            replacement: None,
            whole_call: false,
            module: None,
            keywords: Vec::new(),
            max_positional: None,
            overflow_reason: None,
            refusal: Some(
                "No exact replacement exists for `imp.get_suffixes`; it returns tuples that the `importlib.machinery` suffix lists do not reproduce.",
            ),
        },
    ]
}

type Target = UsageTarget<Rule>;

static FROM_IMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^from{}+imp{}+import(?-u:\b)",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static FROM_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^from{}+([A-Za-z0-9_.]+){}+import{}+(?s:.+)$",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static IMPORTLIB_UTIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?:^|,){}*util{}*(?:,|$)",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static INDENT_ONLY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^{}*$", js_space_pattern(r"\s"))).unwrap());
static COMMENT_TAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^{}*(?:#.*)?$", js_space_pattern(r"\s"))).unwrap());

fn matchers(rule: &Rule) -> Vec<UsageMatcher> {
    vec![UsageMatcher::Symbol {
        language: SourceLanguage::Python,
        module: Some("imp".to_owned()),
        symbol: rule.symbol.to_owned(),
        shape: velella_ebb::types::domain::SymbolShape::Call,
        option: None,
        argument: None,
        replacement: None,
    }]
}

/// Rewrites `imp` calls with an exact replacement and updates the `import imp` line.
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
    let rules = rules();
    let analysis = analyze_targets(
        result,
        &rules,
        |rule| rule.id.to_owned(),
        matchers,
        |rule| rule.id.to_owned(),
        |rule, usage| synthetic_finding(rule.id, rule.title, Severity::High, usage, false),
        Vec::new(),
    )?;
    let groups = group_by_path(&analysis.targets);
    plan_each_file(&groups, |path, targets| {
        plan_path(&result.root, path, targets, refuse)
    })
}

fn plan_path(
    repository_root: &str,
    path: &str,
    file_targets: &[Target],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Option<TrackedPatch>> {
    let source = match read_repository_file(repository_root, path, "source file") {
        Ok(text) => text,
        Err(reason) => {
            decline_all(file_targets, refuse, &reason);
            return Ok(None);
        }
    };
    let Some(tree) = parse_source(
        crate::port::usage::tree_sitter::Grammar::Python,
        &source,
        None,
    )?
    else {
        decline_all(file_targets, refuse, "The source file could not be parsed.");
        return Ok(None);
    };
    let root = tree.root_node();
    if root.has_error() {
        decline_all(file_targets, refuse, "The source file has syntax errors.");
        return Ok(None);
    }
    plan_source(path, root, &source, file_targets, refuse)
}

fn inspect_imports<'a>(root: Node<'a>, source: &str) -> Imports<'a> {
    let from_import = descendants_of_type(root, &["import_from_statement"])
        .into_iter()
        .find(|node| FROM_IMP.is_match(node_text(*node, source)));
    if from_import.is_some() {
        return Imports {
            statement: None,
            problem: Some(
                "The module is imported with `from imp import ...`; the codemod rewrites only `import imp`."
                    .to_owned(),
            ),
        };
    }
    let mut statement: Option<Node<'a>> = None;
    for node in descendants_of_type(root, &["import_statement"]) {
        let names = named_child_nodes(node);
        let alias = names.iter().find(|child| {
            child.kind() == "aliased_import"
                && child_by_field(**child, "name")
                    .is_some_and(|name| node_text(name, source) == "imp")
        });
        if alias.is_some() {
            return Imports {
                statement: None,
                problem: Some(
                    "The module is imported as `import imp as ...`; the codemod rewrites only `import imp`."
                        .to_owned(),
                ),
            };
        }
        let mentions_imp = names
            .iter()
            .any(|child| child.kind() == "dotted_name" && node_text(*child, source) == "imp");
        if !mentions_imp {
            continue;
        }
        let imports: Vec<Node<'a>> = names
            .iter()
            .copied()
            .filter(|child| matches!(child.kind(), "dotted_name" | "aliased_import"))
            .collect();
        if imports.len() != 1 {
            return Imports {
                statement: None,
                problem: Some(
                    "The `import imp` statement imports other modules, so its line is not replaced."
                        .to_owned(),
                ),
            };
        }
        if statement.is_some() {
            return Imports {
                statement: None,
                problem: Some("The file imports `imp` more than once.".to_owned()),
            };
        }
        statement = Some(node);
    }
    let Some(statement) = statement else {
        return Imports {
            statement: None,
            problem: Some("No `import imp` statement was found.".to_owned()),
        };
    };
    let line_start = line_start_byte(source, statement.start_byte());
    let newline = source[statement.end_byte().min(source.len())..]
        .find('\n')
        .map(|index| statement.end_byte() + index);
    let line_end = newline.unwrap_or(source.len());
    let prefix = &source[line_start..statement.start_byte().min(source.len())];
    let suffix = &source[statement.end_byte().min(source.len())..line_end];
    if !INDENT_ONLY.is_match(prefix) || !COMMENT_TAIL.is_match(suffix) {
        return Imports {
            statement: None,
            problem: Some("The `import imp` statement shares its line with other code.".to_owned()),
        };
    }
    Imports {
        statement: Some(statement),
        problem: None,
    }
}

struct Imports<'a> {
    statement: Option<Node<'a>>,
    problem: Option<String>,
}

struct Rewrites {
    edits: Vec<Edit>,
    rewritten: HashSet<usize>,
    needed: Vec<&'static str>,
}

fn plan_source(
    path: &str,
    root: Node<'_>,
    source: &str,
    file_targets: &[Target],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Option<TrackedPatch>> {
    let imports = inspect_imports(root, source);
    let calls = calls_by_callee(root, source, &["call"]);
    let rewrites = rewrites_for(file_targets, &calls, source, &imports, refuse);
    if rewrites.edits.is_empty() {
        return Ok(None);
    }
    let existing = imported_modules(root, source);
    let mut seen: IndexSet<&str> = IndexSet::new();
    let additions: Vec<&str> = rewrites
        .needed
        .iter()
        .copied()
        .filter(|module| seen.insert(module))
        .filter(|module| !is_imported(module, &existing))
        .collect();
    let statement = required(imports.statement, "the `import imp` statement")?;
    let remaining = has_remaining_imp_reference(root, source, &rewrites.rewritten);
    let import_edit = import_edit_for(statement, &additions, remaining, source);
    let mut edits = rewrites.edits;
    if let Some(edit) = import_edit {
        edits.push(edit);
    }
    Ok(patch_for(path, source, &edits, false))
}

fn rewrites_for(
    file_targets: &[Target],
    calls: &BTreeMap<usize, Vec<Node<'_>>>,
    source: &str,
    imports: &Imports<'_>,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Rewrites {
    let mut edits = Vec::new();
    let mut rewritten = HashSet::new();
    let mut needed = Vec::new();
    for target in sort_targets(file_targets, |candidate| candidate.rule.id.to_owned()) {
        if let Some(problem) = &imports.problem {
            refuse(&target.finding, problem);
            continue;
        }
        if let Some(refusal) = target.rule.refusal {
            refuse(&target.finding, refusal);
            continue;
        }
        match rewrite_for(&target, calls, source) {
            Ok((edit, callee_start)) => {
                edits.push(edit);
                rewritten.insert(callee_start);
                if let Some(module) = target.rule.module {
                    needed.push(module);
                }
            }
            Err(reason) => refuse(&target.finding, &reason),
        }
    }
    Rewrites {
        edits,
        rewritten,
        needed,
    }
}

fn rewrite_for(
    target: &Target,
    calls: &BTreeMap<usize, Vec<Node<'_>>>,
    source: &str,
) -> Result<(Edit, usize), String> {
    let usage = &target.usage;
    let rule = &target.rule;
    let (Some(line), Some(column)) = (usage.location.line, usage.location.column) else {
        return Err("The usage has no line and column to rewrite.".to_owned());
    };
    let offset = offset_of(source, line, column);
    if offset == -1 {
        return Err("The reported line and column are not in the source file.".to_owned());
    }
    let Some(candidates) = calls.get(&(offset as usize)) else {
        return Err(format!(
            "No `imp.{}` call is at the reported location.",
            rule.symbol
        ));
    };
    for call in candidates {
        let Some(callee) = child_by_field(*call, "function") else {
            continue;
        };
        if callee.kind() != "attribute" {
            continue;
        }
        let Some(object) = child_by_field(callee, "object") else {
            continue;
        };
        let Some(attribute) = child_by_field(callee, "attribute") else {
            continue;
        };
        if object.kind() != "identifier" || node_text(object, source) != "imp" {
            continue;
        }
        if attribute.kind() != "identifier" || node_text(attribute, source) != rule.symbol {
            continue;
        }
        let Some(args) = child_by_field(*call, "arguments") else {
            return Err("The call has no argument list.".to_owned());
        };
        let values = named_child_nodes(args);
        if let Some(reason) = check_arguments(rule, &values, source) {
            return Err(reason);
        }
        let replacement =
            required(rule.replacement, "replacement").map_err(|error| error.message)?;
        let edit = if rule.whole_call {
            Edit::new(
                start_utf16(*call, source),
                end_utf16(*call, source),
                replacement,
            )
        } else {
            Edit::new(
                start_utf16(callee, source),
                end_utf16(callee, source),
                replacement,
            )
        };
        return Ok((edit, start_utf16(callee, source)));
    }
    Err(format!(
        "The call at the reported location is not a direct `imp.{}` attribute.",
        rule.symbol
    ))
}

fn check_arguments(rule: &Rule, args: &[Node<'_>], source: &str) -> Option<String> {
    if rule.whole_call {
        return if args.is_empty() {
            None
        } else {
            Some(format!(
                "`imp.{}` takes no arguments, so it is not replaced by a constant.",
                rule.symbol
            ))
        };
    }
    let mut positional = 0usize;
    for argument in args {
        if argument.kind() == "keyword_argument" {
            let name = child_by_field(*argument, "name").map(|name| node_text(name, source));
            if let Some(name) = name
                && rule.keywords.contains(&name)
            {
                continue;
            }
            return Some(format!(
                "The replacement `{}` does not accept the keyword argument `{}`.",
                rule.replacement.unwrap_or("unknown"),
                name.unwrap_or("unknown")
            ));
        }
        if matches!(argument.kind(), "list_splat" | "dictionary_splat") {
            return Some(
                "The call uses a splat argument, so its argument names are not visible in the source text."
                    .to_owned(),
            );
        }
        positional += 1;
    }
    if positional > rule.max_positional.unwrap_or(0) {
        return Some(rule.overflow_reason.map(str::to_owned).unwrap_or_else(|| {
            format!("`imp.{}` takes fewer positional arguments.", rule.symbol)
        }));
    }
    None
}

fn line_start_byte(source: &str, start: usize) -> usize {
    source[..start.min(source.len())]
        .rfind('\n')
        .map_or(0, |index| index + 1)
}

/// The module names an `import` statement binds, plus `importlib.util` when a from-import names it.
pub fn imported_modules(root: Node<'_>, source: &str) -> IndexSet<String> {
    let mut modules = IndexSet::new();
    for node in descendants_of_type(root, &["import_statement"]) {
        for child in named_child_nodes(node) {
            if child.kind() == "dotted_name" {
                modules.insert(node_text(child, source).to_owned());
            }
        }
    }
    for node in descendants_of_type(root, &["import_from_statement"]) {
        if let Some(matched) = FROM_IMPORT.captures(node_text(node, source)) {
            let module = matched.get(1).map(|m| m.as_str()).unwrap_or("");
            let names = matched.get(2).map(|m| m.as_str()).unwrap_or("");
            if module == "importlib" && IMPORTLIB_UTIL.is_match(names) {
                modules.insert("importlib.util".to_owned());
            }
        }
    }
    modules
}

/// `import importlib.util` also binds `importlib`, so one import satisfies both replacements.
pub fn is_imported(module: &str, existing: &IndexSet<String>) -> bool {
    if module == "importlib" {
        return existing
            .iter()
            .any(|name| name == "importlib" || name.starts_with("importlib."));
    }
    existing.contains(module)
}

fn has_remaining_imp_reference(root: Node<'_>, source: &str, rewritten: &HashSet<usize>) -> bool {
    for node in descendants_of_type(root, &["identifier"]) {
        if node_text(node, source) != "imp" || inside_import(node) {
            continue;
        }
        if let Some(parent) = node.parent()
            && parent.kind() == "attribute"
            && child_by_field(parent, "attribute")
                .is_some_and(|attribute| attribute.id() == node.id())
        {
            continue;
        }
        if !rewritten.contains(&start_utf16(node, source)) {
            return true;
        }
    }
    false
}

fn inside_import(node: Node<'_>) -> bool {
    let mut current = node.parent();
    while let Some(parent) = current {
        if matches!(parent.kind(), "import_statement" | "import_from_statement") {
            return true;
        }
        current = parent.parent();
    }
    false
}

/// Adds the missing imports after `import imp`, or replaces that line when no `imp` reference remains.
pub fn import_edit_for(
    statement: Node<'_>,
    additions: &[&str],
    remaining: bool,
    source: &str,
) -> Option<Edit> {
    if additions.is_empty() && remaining {
        return None;
    }
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let line_start = line_start_byte(source, statement.start_byte());
    let indent = &source[line_start..statement.start_byte().min(source.len())];
    let lines: Vec<String> = additions
        .iter()
        .map(|module| format!("{indent}import {module}"))
        .collect();
    let newline_index = source[statement.end_byte().min(source.len())..]
        .find('\n')
        .map(|index| statement.end_byte() + index);
    if remaining {
        if lines.is_empty() {
            return None;
        }
        let insert_at = match newline_index {
            Some(index) => slice_utf16_len(source, index + 1),
            None => utf16_len(source),
        };
        return Some(Edit::new(
            insert_at,
            insert_at,
            format!("{}{newline}", lines.join(newline)),
        ));
    }
    let end = match newline_index {
        Some(index) => utf16_len(&source[..index + 1]),
        None => utf16_len(source),
    };
    let start = utf16_len(&source[..line_start]);
    let replacement = if lines.is_empty() {
        String::new()
    } else {
        format!("{}{newline}", lines.join(newline))
    };
    Some(Edit::new(start, end, replacement))
}

fn slice_utf16_len(source: &str, byte_end: usize) -> usize {
    utf16_len(&source[..byte_end.min(source.len())])
}
