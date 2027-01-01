//! Port of `src/fix/codemods/node-buffer.ts`.

use std::collections::BTreeMap;

use tree_sitter::Node;

use crate::port::fix::codemods::shared::ast::{
    calls_by_callee, child_by_field, end_utf16, named_child_nodes, node_text, start_utf16,
};
use crate::port::fix::codemods::shared::edits::{Edit, TrackedPatch, patch_for};
use crate::port::fix::codemods::shared::plan::{
    decline_all, group_by_path, plan_each_file, sort_targets,
};
use crate::port::fix::codemods::shared::source::{offset_of, read_parseable_file};
use crate::port::fix::codemods::shared::targets::{
    UsageTarget, analyze_targets, synthetic_finding,
};
use crate::port::required::{CoreResult, JsError, required};
use crate::port::usage::tree_sitter::parse_source;
use crate::types::{FilePatch, Finding, ScanResult, Severity, SourceLanguage, UsageMatcher};

#[derive(Clone, Debug)]
pub struct Rule {
    id: &'static str,
    name: &'static str,
    construct_only: bool,
    replacement_number: &'static str,
    replacement_string: Option<&'static str>,
    replacement_array: Option<&'static str>,
    title: &'static str,
    severity: Severity,
    matchers: Vec<UsageMatcher>,
}

fn symbol_matcher(
    language: SourceLanguage,
    module: Option<&str>,
    symbol: &str,
    shape: &str,
) -> UsageMatcher {
    let shape = match shape {
        "construct" => velella_ebb::types::domain::SymbolShape::Construct,
        _ => velella_ebb::types::domain::SymbolShape::Call,
    };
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

fn rules() -> Vec<Rule> {
    vec![
        Rule {
            id: "nodejs.symbol.buffer.constructor",
            name: "Buffer",
            construct_only: false,
            replacement_number: "Buffer.alloc",
            replacement_string: Some("Buffer.from"),
            replacement_array: Some("Buffer.from"),
            title: "The Buffer() constructor is deprecated",
            severity: Severity::Medium,
            matchers: vec![
                symbol_matcher(SourceLanguage::Javascript, None, "Buffer", "construct"),
                symbol_matcher(SourceLanguage::Javascript, None, "Buffer", "call"),
                symbol_matcher(SourceLanguage::Typescript, None, "Buffer", "construct"),
                symbol_matcher(SourceLanguage::Typescript, None, "Buffer", "call"),
            ],
        },
        Rule {
            id: "nodejs.symbol.slowbuffer",
            name: "SlowBuffer",
            construct_only: true,
            replacement_number: "Buffer.allocUnsafeSlow",
            replacement_string: None,
            replacement_array: None,
            title: "SlowBuffer has been removed",
            severity: Severity::High,
            matchers: vec![
                symbol_matcher(
                    SourceLanguage::Javascript,
                    Some("buffer"),
                    "SlowBuffer",
                    "construct",
                ),
                symbol_matcher(
                    SourceLanguage::Javascript,
                    Some("buffer"),
                    "SlowBuffer",
                    "call",
                ),
                symbol_matcher(
                    SourceLanguage::Typescript,
                    Some("buffer"),
                    "SlowBuffer",
                    "construct",
                ),
                symbol_matcher(
                    SourceLanguage::Typescript,
                    Some("buffer"),
                    "SlowBuffer",
                    "call",
                ),
            ],
        },
    ]
}

type Target = UsageTarget<Rule>;

fn is_type_assertion(kind: &str) -> bool {
    matches!(
        kind,
        "as_expression" | "satisfies_expression" | "type_assertion" | "non_null_expression"
    )
}

enum Classification {
    Kind(&'static str),
    Reason(String),
}

/// The patch for one file's targets, or `None` when no call changes; every refusal is reported.
pub fn plan_file(
    root: &str,
    path: &str,
    file_targets: &[Target],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Option<TrackedPatch>> {
    let decline = |refuse: &mut dyn FnMut(&Finding, &str), reason: &str| {
        decline_all(file_targets, refuse, reason);
        Ok(None)
    };
    let first = required(file_targets.first(), "the file target")?;
    let (source, grammar) = match read_parseable_file(root, path, first.usage.language) {
        Ok(value) => value,
        Err(reason) => return decline(refuse, &reason),
    };
    let Some(tree) = parse_source(grammar, &source, None)? else {
        return decline(refuse, "The source file could not be parsed.");
    };
    let root_node = tree.root_node();
    let calls = calls_by_callee(root_node, &source, &["call_expression", "new_expression"]);
    let mut edits: Vec<Edit> = Vec::new();
    for target in sort_targets(file_targets, |candidate| candidate.rule.id.to_owned()) {
        match rewrite_for(&target, &calls, &source) {
            Ok(edit) => edits.push(edit),
            Err(reason) => refuse(&target.finding, &reason),
        }
    }
    Ok(patch_for(path, &source, &edits, false))
}

/// Plans the Node Buffer rewrites for the findings in `result`.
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
        |rule| rule.matchers.clone(),
        |rule| rule.id.to_owned(),
        |rule, usage| synthetic_finding(rule.id, rule.title, rule.severity, usage, false),
        Vec::new(),
    )?;
    let groups = group_by_path(&analysis.targets);
    plan_each_file(&groups, |path, targets| {
        plan_file(&result.root, path, targets, refuse)
    })
}

fn rewrite_for(
    target: &Target,
    calls: &BTreeMap<usize, Vec<Node<'_>>>,
    source: &str,
) -> Result<Edit, String> {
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
            "No {} call is at the reported location.",
            rule.name
        ));
    };
    for call in candidates {
        let is_new = call.kind() == "new_expression";
        let callee = if is_new {
            child_by_field(*call, "constructor")
        } else {
            child_by_field(*call, "function")
        };
        let Some(callee) = callee else {
            continue;
        };
        if callee.kind() != "identifier" || node_text(callee, source) != rule.name {
            continue;
        }
        if rule.construct_only && !is_new {
            return Err(format!(
                "`{}` is only rewritten when it is constructed with `new`.",
                rule.name
            ));
        }
        let Some(args) = child_by_field(*call, "arguments") else {
            return Err("The call has no argument list.".to_owned());
        };
        let values = named_child_nodes(args);
        let kind = match classify(&values, source)? {
            Classification::Kind(kind) => kind,
            Classification::Reason(reason) => return Err(reason),
        };
        let replacement = match kind {
            "number" => Some(rule.replacement_number),
            "string" => rule.replacement_string,
            _ => rule.replacement_array,
        }
        .ok_or_else(|| format!("`{}` does not accept {kind} literals.", rule.name))?;
        let start = if is_new {
            start_utf16(*call, source)
        } else {
            start_utf16(callee, source)
        };
        return Ok(Edit::new(start, end_utf16(callee, source), replacement));
    }
    Err(format!(
        "The call at the reported location is not a direct reference to `{}`.",
        rule.name
    ))
}

fn classify(values: &[Node<'_>], source: &str) -> Result<Classification, String> {
    if values.is_empty() {
        return Ok(Classification::Reason(
            "The call passes no argument, so its kind is not known from the source text."
                .to_owned(),
        ));
    }
    let first = unwrap_parentheses(values[0]);
    if is_type_assertion(first.kind()) {
        return Ok(Classification::Reason(
            "The argument has a TypeScript type assertion, so its runtime kind is not rewritten."
                .to_owned(),
        ));
    }
    match first.kind() {
        "number" => classify_number(first, values, source),
        "string" | "template_string" => classify_string(first, values, source),
        "array" => classify_array(first, values),
        kind => Ok(Classification::Reason(format!(
            "The argument is {}; only a number, string, or array literal is rewritten.",
            describe(kind)
        ))),
    }
}

fn classify_number(
    first: Node<'_>,
    values: &[Node<'_>],
    source: &str,
) -> Result<Classification, String> {
    let text = node_text(first, source);
    if text.ends_with(['n', 'N']) {
        return Ok(Classification::Reason(
            "The argument is a BigInt literal, not a number literal.".to_owned(),
        ));
    }
    if values.len() != 1 {
        return Ok(Classification::Reason(
            "The numeric form takes exactly one argument.".to_owned(),
        ));
    }
    Ok(Classification::Kind("number"))
}

fn classify_string(
    first: Node<'_>,
    values: &[Node<'_>],
    source: &str,
) -> Result<Classification, String> {
    if first.kind() == "template_string" && has_substitution(first) {
        return Ok(Classification::Reason(
            "The template literal has substitutions, so its value is not known from the source text."
                .to_owned(),
        ));
    }
    if values.len() > 2 {
        return Ok(Classification::Reason(
            "The string form takes at most a string literal encoding.".to_owned(),
        ));
    }
    if let Some(encoding) = values.get(1)
        && let Some(problem) = encoding_problem(*encoding, source)
    {
        return Ok(Classification::Reason(problem));
    }
    Ok(Classification::Kind("string"))
}

fn has_substitution(node: Node<'_>) -> bool {
    named_child_nodes(node)
        .into_iter()
        .any(|child| child.kind() == "template_substitution")
}

fn encoding_problem(encoding: Node<'_>, source: &str) -> Option<String> {
    let unwrapped = unwrap_parentheses(encoding);
    if is_type_assertion(unwrapped.kind()) {
        return Some(
            "The encoding argument has a TypeScript type assertion, so its runtime kind is not rewritten."
                .to_owned(),
        );
    }
    if unwrapped.kind() != "string" {
        let _ = source;
        return Some("The second argument is not a string literal encoding.".to_owned());
    }
    None
}

fn classify_array(_first: Node<'_>, values: &[Node<'_>]) -> Result<Classification, String> {
    if values.len() != 1 {
        return Ok(Classification::Reason(
            "The array form takes exactly one argument.".to_owned(),
        ));
    }
    Ok(Classification::Kind("array"))
}

fn unwrap_parentheses(node: Node<'_>) -> Node<'_> {
    let mut current = node;
    while current.kind() == "parenthesized_expression" {
        let Some(inner) = named_child_nodes(current).into_iter().next() else {
            return current;
        };
        current = inner;
    }
    current
}

fn describe(kind: &str) -> String {
    match kind {
        "identifier" => "an identifier".to_owned(),
        "call_expression" => "a call expression".to_owned(),
        "new_expression" => "a construction".to_owned(),
        "member_expression" => "a member expression".to_owned(),
        "binary_expression" => "a binary expression".to_owned(),
        "unary_expression" => "a unary expression".to_owned(),
        "spread_element" => "a spread argument".to_owned(),
        other => format!("a {}", other.replace('_', " ")),
    }
}

#[allow(dead_code)]
fn type_error(message: &str) -> JsError {
    JsError::type_error(message)
}
