//! Port of `src/fix/codemods/python-utcnow.ts`.

use std::collections::BTreeMap;

use tree_sitter::Node;

use crate::port::fix::codemods::shared::ast::{
    calls_by_callee, child_by_field, descendants_of_type, end_utf16, named_child_nodes, node_text,
    start_utf16,
};
use crate::port::fix::codemods::shared::edits::{Edit, TrackedPatch, apply_edits, diff_for};
use crate::port::fix::codemods::shared::plan::{
    decline_all, group_by_path, plan_each_file, sort_targets,
};
use crate::port::fix::codemods::shared::source::{offset_of, read_repository_file};
use crate::port::fix::codemods::shared::targets::{
    UsageTarget, analyze_targets, synthetic_finding,
};
use crate::port::required::{CoreResult, js_trim, required};
use crate::port::usage::support::is_js_whitespace;
use crate::port::usage::tree_sitter::{Grammar, parse_source};
use crate::types::{FilePatch, Finding, ScanResult, Severity, SourceLanguage, UsageMatcher};

#[derive(Clone, Debug)]
pub struct Rule {
    id: &'static str,
    symbol: &'static str,
    title: &'static str,
}

fn rules() -> Vec<Rule> {
    vec![
        Rule {
            id: "python.symbol.datetime.utcnow",
            symbol: "utcnow",
            title: "datetime.utcnow is deprecated",
        },
        Rule {
            id: "python.symbol.datetime.utcfromtimestamp",
            symbol: "utcfromtimestamp",
            title: "datetime.utcfromtimestamp is deprecated",
        },
    ]
}

type Target = UsageTarget<Rule>;

struct Shape<'a> {
    prefix: String,
    timezone: String,
    from_import: Option<Node<'a>>,
}

struct Imports<'a> {
    module_head: Option<String>,
    class_import: Option<Node<'a>>,
    aliased_class: Option<String>,
    star: bool,
    timezone_imported: bool,
    timezone_conflict: bool,
}

fn matchers(rule: &Rule) -> Vec<UsageMatcher> {
    vec![UsageMatcher::Symbol {
        language: SourceLanguage::Python,
        module: Some("datetime".to_owned()),
        symbol: format!("datetime.{}", rule.symbol),
        shape: velella_ebb::types::domain::SymbolShape::Call,
        option: None,
        argument: None,
        replacement: None,
    }]
}

/// Rewrites the two deprecated `datetime` methods while preserving each file's import shape.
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
        |rule, usage| synthetic_finding(rule.id, rule.title, Severity::Medium, usage, false),
        Vec::new(),
    )?;
    let groups = group_by_path(&analysis.targets);
    plan_each_file(&groups, |path, targets| {
        plan_file(&result.root, path, targets, refuse).map(|patch| patch.map(TrackedPatch::from))
    })
}

/// The patch for one file's targets, or `None` when no call in the file changes.
pub fn plan_file(
    root: &str,
    path: &str,
    file_targets: &[Target],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Option<FilePatch>> {
    let before = match read_repository_file(root, path, "source file") {
        Ok(text) => text,
        Err(reason) => {
            decline_all(file_targets, refuse, &reason);
            return Ok(None);
        }
    };
    let Some(tree) = parse_source(Grammar::Python, &before, None)? else {
        decline_all(file_targets, refuse, "The source file could not be parsed.");
        return Ok(None);
    };
    let root_node = tree.root_node();
    if root_node.has_error() {
        decline_all(file_targets, refuse, "The source file has syntax errors.");
        return Ok(None);
    }
    let Some(text) = rewrite_source(root_node, &before, file_targets, refuse) else {
        return Ok(None);
    };
    Ok(diff_for(path, &before, &text))
}

/// The file with its rewritable calls rewritten, or `None` when none of the file's targets can be rewritten.
pub fn rewrite_source(
    root: Node<'_>,
    before: &str,
    file_targets: &[Target],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Option<String> {
    let calls = calls_by_callee(root, before, &["call"]);
    let imports = inspect_datetime_imports(root, before);
    let shape = shape_for(&imports);
    let problem = shape_problem(&imports, shape.as_ref(), before);
    let mut edits: Vec<Edit> = Vec::new();
    let mut rewrote = false;
    for target in sort_targets(file_targets, |candidate| candidate.rule.id.to_owned()) {
        if let Some(problem) = &problem {
            refuse(&target.finding, problem);
            continue;
        }
        let shape = shape.as_ref().expect("shape checked above");
        match rewrite_for(&target, &calls, shape, before) {
            Ok(new_edits) => {
                edits.extend(new_edits);
                rewrote = true;
            }
            Err(reason) => refuse(&target.finding, &reason),
        }
    }
    if !rewrote {
        return None;
    }
    if let Some(shape) = &shape
        && let Some(statement) = shape.from_import
        && !imports.timezone_imported
    {
        edits.push(timezone_edit_for(statement, before));
    }
    Some(apply_edits(before, &edits))
}

fn inspect_datetime_imports<'a>(root: Node<'a>, source: &str) -> Imports<'a> {
    let mut imports = Imports {
        module_head: None,
        class_import: None,
        aliased_class: None,
        star: false,
        timezone_imported: false,
        timezone_conflict: false,
    };
    for node in descendants_of_type(root, &["import_statement"]) {
        inspect_module_import(node, source, &mut imports);
    }
    for node in descendants_of_type(root, &["import_from_statement"]) {
        inspect_from_import(node, source, &mut imports);
    }
    imports.timezone_conflict =
        imports.timezone_conflict || binds_timezone_outside_datetime_imports(root, source);
    imports
}

fn inspect_module_import(statement: Node<'_>, source: &str, imports: &mut Imports<'_>) {
    for child in named_child_nodes(statement) {
        if child.kind() == "dotted_name" && node_text(child, source) == "datetime" {
            imports
                .module_head
                .get_or_insert_with(|| "datetime".to_owned());
        }
        if child.kind() == "aliased_import"
            && child_by_field(child, "name")
                .is_some_and(|name| node_text(name, source) == "datetime")
            && imports.module_head.is_none()
            && let Some(alias) = child_by_field(child, "alias")
        {
            imports.module_head = Some(node_text(alias, source).to_owned());
        }
        if binds_name(child, "timezone", source) {
            imports.timezone_conflict = true;
        }
    }
}

fn inspect_from_import<'a>(statement: Node<'a>, source: &str, imports: &mut Imports<'a>) {
    let Some(module_node) = child_by_field(statement, "module_name") else {
        return;
    };
    if node_text(module_node, source) != "datetime" {
        imports.timezone_conflict = imports.timezone_conflict
            || named_child_nodes(statement).into_iter().any(|child| {
                child.id() != module_node.id() && binds_name(child, "timezone", source)
            });
        return;
    }
    if named_child_nodes(statement)
        .into_iter()
        .any(|child| child.kind() == "wildcard_import")
    {
        imports.star = true;
        return;
    }
    for child in named_child_nodes(statement) {
        if child.id() != module_node.id() {
            inspect_datetime_name(statement, child, imports, source);
        }
    }
}

fn inspect_datetime_name<'a>(
    statement: Node<'a>,
    child: Node<'a>,
    imports: &mut Imports<'a>,
    source: &str,
) {
    if child.kind() == "dotted_name" {
        if node_text(child, source) == "datetime" && imports.class_import.is_none() {
            imports.class_import = Some(statement);
        }
        if node_text(child, source) == "timezone" {
            imports.timezone_imported = true;
        }
        return;
    }
    if child.kind() != "aliased_import" {
        return;
    }
    let name = child_by_field(child, "name").map(|node| node_text(node, source));
    let alias = child_by_field(child, "alias").map(|node| node_text(node, source));
    if name == Some("datetime") && imports.aliased_class.is_none() {
        imports.aliased_class = alias.map(str::to_owned);
    }
    if alias == Some("timezone") && name != Some("timezone") {
        imports.timezone_conflict = true;
    }
}

fn binds_name(node: Node<'_>, name: &str, source: &str) -> bool {
    (node.kind() == "dotted_name" && node_text(node, source) == name)
        || (node.kind() == "aliased_import"
            && child_by_field(node, "alias").is_some_and(|alias| node_text(alias, source) == name))
}

fn is_timezone_name(node: Option<Node<'_>>, source: &str) -> bool {
    node.is_some_and(|node| node.kind() == "identifier" && node_text(node, source) == "timezone")
}

fn binds_timezone_outside_datetime_imports(root: Node<'_>, source: &str) -> bool {
    assigns_timezone(root, source)
        || defines_timezone(root, source)
        || parameter_names_timezone(root, source)
        || as_alias_names_timezone(root, source)
        || declares_timezone_global(root, source)
}

fn assigns_timezone(root: Node<'_>, source: &str) -> bool {
    descendants_of_type(
        root,
        &[
            "assignment",
            "augmented_assignment",
            "for_statement",
            "for_in_clause",
            "named_expression",
        ],
    )
    .into_iter()
    .any(|node| {
        is_timezone_name(
            child_by_field(node, "left").or_else(|| child_by_field(node, "name")),
            source,
        )
    })
}

fn defines_timezone(root: Node<'_>, source: &str) -> bool {
    descendants_of_type(root, &["function_definition", "class_definition"])
        .into_iter()
        .any(|node| {
            child_by_field(node, "name").is_some_and(|name| node_text(name, source) == "timezone")
        })
}

fn parameter_names_timezone(root: Node<'_>, source: &str) -> bool {
    descendants_of_type(root, &["parameters", "lambda_parameters"])
        .into_iter()
        .any(|node| {
            named_child_nodes(node)
                .into_iter()
                .any(|parameter| is_timezone_name(parameter_name(parameter), source))
        })
}

fn parameter_name(parameter: Node<'_>) -> Option<Node<'_>> {
    if parameter.kind() == "identifier" {
        return Some(parameter);
    }
    if matches!(
        parameter.kind(),
        "list_splat_pattern" | "dictionary_splat_pattern"
    ) {
        return parameter.named_child(0);
    }
    child_by_field(parameter, "name")
}

fn as_alias_names_timezone(root: Node<'_>, source: &str) -> bool {
    descendants_of_type(root, &["as_pattern"])
        .into_iter()
        .any(|node| {
            child_by_field(node, "alias")
                .is_some_and(|alias| node_text(alias, source) == "timezone")
        })
}

fn declares_timezone_global(root: Node<'_>, source: &str) -> bool {
    descendants_of_type(root, &["global_statement", "nonlocal_statement"])
        .into_iter()
        .any(|node| {
            named_child_nodes(node)
                .into_iter()
                .any(|child| is_timezone_name(Some(child), source))
        })
}

fn shape_for<'a>(imports: &Imports<'a>) -> Option<Shape<'a>> {
    if imports.module_head.is_some()
        && imports.class_import.is_some()
        && imports.module_head.as_deref() == Some("datetime")
    {
        return None;
    }
    if let Some(statement) = imports.class_import {
        return Some(Shape {
            prefix: "datetime".to_owned(),
            timezone: "timezone.utc".to_owned(),
            from_import: Some(statement),
        });
    }
    if let Some(module_head) = &imports.module_head {
        return Some(Shape {
            prefix: format!("{module_head}.datetime"),
            timezone: format!("{module_head}.timezone.utc"),
            from_import: None,
        });
    }
    None
}

fn shape_problem(imports: &Imports<'_>, shape: Option<&Shape<'_>>, source: &str) -> Option<String> {
    let Some(shape) = shape else {
        if let Some(aliased) = &imports.aliased_class
            && imports.class_import.is_none()
            && imports.module_head.is_none()
        {
            return Some(format!(
                "The class is imported as `from datetime import datetime as {aliased}`; the codemod rewrites only the plain `datetime` name."
            ));
        }
        if imports.class_import.is_some() && imports.module_head.is_some() {
            return Some(
                "The file binds `datetime` both as the module and as the class imported by name, so the codemod cannot tell which binding a call reads."
                    .to_owned(),
            );
        }
        return Some(
            "No `datetime` import was found, so the calls cannot be rewritten.".to_owned(),
        );
    };
    if imports.star {
        return Some(
            "The file uses `from datetime import *`, so the codemod cannot tell where the names come from."
                .to_owned(),
        );
    }
    if let Some(statement) = shape.from_import
        && !imports.timezone_imported
    {
        if imports.timezone_conflict {
            return Some(
                "`timezone` is already bound to something other than `datetime.timezone` in this file."
                    .to_owned(),
            );
        }
        let text = node_text(statement, source);
        if text.contains('(') || text.contains('\n') {
            return Some(
                "The `from datetime import datetime` statement is parenthesized or spans several lines, so `timezone` cannot be added to it."
                    .to_owned(),
            );
        }
    }
    None
}

fn receiver_of<'a>(call: Node<'a>, source: &str) -> Option<Node<'a>> {
    let callee = child_by_field(call, "function")?;
    if callee.kind() != "attribute" {
        return None;
    }
    let object = child_by_field(callee, "object")?;
    let _ = source;
    matches!(object.kind(), "identifier" | "attribute").then_some(object)
}

fn rewrite_for(
    target: &Target,
    calls: &BTreeMap<usize, Vec<Node<'_>>>,
    shape: &Shape<'_>,
    source: &str,
) -> Result<Vec<Edit>, String> {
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
            "No `datetime.{}` call is at the reported location.",
            rule.symbol
        ));
    };
    let mismatch = || {
        format!(
            "The call at the reported location is not a direct `{}.{}` through the file's datetime import.",
            shape.prefix, rule.symbol
        )
    };
    let call = candidates
        .iter()
        .copied()
        .find(|candidate| receiver_of(*candidate, source).is_some());
    let Some(call) = call else {
        return Err(mismatch());
    };
    let Some(receiver) = receiver_of(call, source) else {
        return Err(mismatch());
    };
    if node_text(receiver, source) != shape.prefix {
        return Err(mismatch());
    }
    let Some(args) = child_by_field(call, "arguments") else {
        return Err("The call has no argument list.".to_owned());
    };
    if args.kind() != "argument_list" {
        return Err("The call has no argument list.".to_owned());
    }
    if let Some(reason) = check_arguments(rule, args, source) {
        return Err(reason);
    }
    let Some(callee) = child_by_field(call, "function") else {
        return Err(mismatch());
    };
    Ok(if rule.symbol == "utcnow" {
        utcnow_edits(call, callee, args, shape, source)
    } else {
        utcfromtimestamp_edits(call, callee, args, shape, source)
    })
}

fn utcnow_edits(
    call: Node<'_>,
    callee: Node<'_>,
    args: Node<'_>,
    shape: &Shape<'_>,
    source: &str,
) -> Vec<Edit> {
    let inner = start_utf16(args, source) + 1;
    vec![
        Edit::new(
            start_utf16(callee, source),
            end_utf16(callee, source),
            format!("{}.now", shape.prefix),
        ),
        Edit::new(inner, inner, shape.timezone.clone()),
        Edit::new(
            end_utf16(call, source),
            end_utf16(call, source),
            ".replace(tzinfo=None)",
        ),
    ]
}

fn utcfromtimestamp_edits(
    call: Node<'_>,
    callee: Node<'_>,
    args: Node<'_>,
    shape: &Shape<'_>,
    source: &str,
) -> Vec<Edit> {
    let last = named_child_nodes(args).into_iter().last();
    let last = last.expect("the timestamp argument");
    vec![
        Edit::new(
            start_utf16(callee, source),
            end_utf16(callee, source),
            format!("{}.fromtimestamp", shape.prefix),
        ),
        Edit::new(
            end_utf16(last, source),
            end_utf16(last, source),
            format!(", {}", shape.timezone),
        ),
        Edit::new(
            end_utf16(call, source),
            end_utf16(call, source),
            ".replace(tzinfo=None)",
        ),
    ]
}

fn check_arguments(rule: &Rule, args: Node<'_>, source: &str) -> Option<String> {
    let arguments = named_child_nodes(args);
    if rule.symbol == "utcnow" {
        let text = node_text(args, source);
        let inner: String = text
            .chars()
            .skip(1)
            .collect::<String>()
            .chars()
            .rev()
            .skip(1)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        let trimmed = inner.trim_matches(is_js_whitespace);
        if !trimmed.is_empty() {
            return Some(
                "`datetime.utcnow` takes no arguments, so the call's arguments cannot be kept."
                    .to_owned(),
            );
        }
        return None;
    }
    if arguments.is_empty() {
        return Some(
            "`datetime.utcfromtimestamp` needs a timestamp argument, so the call is left alone."
                .to_owned(),
        );
    }
    for argument in arguments {
        if argument.kind() == "keyword_argument" {
            return Some(
                "`datetime.utcfromtimestamp` takes no keyword arguments, so the call is left alone."
                    .to_owned(),
            );
        }
        if matches!(argument.kind(), "list_splat" | "dictionary_splat") {
            return Some(
                "The call uses a splat argument, so its argument names are not visible in the source text."
                    .to_owned(),
            );
        }
    }
    None
}

/// Adds `timezone` to the single-line `from datetime import ...` statement that names the class.
pub fn timezone_edit_for(statement: Node<'_>, source: &str) -> Edit {
    let names: Vec<Node<'_>> = named_child_nodes(statement)
        .into_iter()
        .filter(|child| matches!(child.kind(), "dotted_name" | "aliased_import"))
        .collect();
    let Some(last) = names.last() else {
        return Edit::new(0, 0, ", timezone");
    };
    let end = end_utf16(*last, source);
    Edit::new(end, end, ", timezone")
}

#[allow(dead_code)]
fn trim_js(text: &str) -> &str {
    js_trim(text)
}

#[allow(dead_code)]
fn missing_import() -> CoreResult<()> {
    required(None::<()>, "the datetime import shape").map(|_| ())
}
