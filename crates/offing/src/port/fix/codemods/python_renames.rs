//! Port of `src/fix/codemods/python-renames.ts`.

use std::collections::{BTreeMap, HashSet};

use indexmap::{IndexMap, IndexSet};
use tree_sitter::Node;

use crate::port::collation::locale_compare;
use crate::port::fix::codemods::shared::ast::{
    child_by_field, descendants_of_type, end_utf16, named_child_nodes, node_text, start_utf16,
};
use crate::port::fix::codemods::shared::edits::{Edit, TrackedPatch, patch_for};
use crate::port::fix::codemods::shared::plan::{
    PlanTarget, decline_all, group_by_path, plan_each_file, sort_targets,
};
use crate::port::fix::codemods::shared::source::{locate, offset_of, read_repository_file};
use crate::port::fix::codemods::shared::targets::synthetic_finding;
use crate::port::required::{CoreResult, js_trim, required};
use crate::port::source_usage::analyze_source_usage;
use crate::port::usage::support::split_lines;
use crate::port::usage::tree_sitter::{Grammar, parse_source};
use crate::types::{
    FilePatch, Finding, ScanResult, Severity, SourceLanguage, SourceLocation, SourceUsage,
    SourceUsageContract, SourceUsageKind, UsageMatcher,
};

#[derive(Clone, Copy, Debug)]
pub struct ModuleRename {
    id: &'static str,
    module: &'static str,
    from: &'static str,
    to: &'static str,
    title: &'static str,
}

fn module_renames() -> Vec<ModuleRename> {
    vec![
        ModuleRename {
            id: "python.symbol.configparser.safeconfigparser",
            module: "configparser",
            from: "SafeConfigParser",
            to: "ConfigParser",
            title: "Configparser.SafeConfigParser has been removed",
        },
        ModuleRename {
            id: "python.symbol.io.openwrapper",
            module: "io",
            from: "OpenWrapper",
            to: "open",
            title: "Io.OpenWrapper has been removed",
        },
    ]
}

#[derive(Clone, Copy, Debug)]
struct Alias {
    from: &'static str,
    to: Option<&'static str>,
}

fn aliases() -> Vec<Alias> {
    vec![
        Alias {
            from: "assertEquals",
            to: Some("assertEqual"),
        },
        Alias {
            from: "assertNotEquals",
            to: Some("assertNotEqual"),
        },
        Alias {
            from: "assert_",
            to: Some("assertTrue"),
        },
        Alias {
            from: "failUnless",
            to: Some("assertTrue"),
        },
        Alias {
            from: "failIf",
            to: Some("assertFalse"),
        },
        Alias {
            from: "failUnlessEqual",
            to: Some("assertEqual"),
        },
        Alias {
            from: "failIfEqual",
            to: Some("assertNotEqual"),
        },
        Alias {
            from: "assertAlmostEquals",
            to: Some("assertAlmostEqual"),
        },
        Alias {
            from: "assertNotAlmostEquals",
            to: Some("assertNotAlmostEqual"),
        },
        Alias {
            from: "failUnlessAlmostEqual",
            to: Some("assertAlmostEqual"),
        },
        Alias {
            from: "failIfAlmostEqual",
            to: Some("assertNotAlmostEqual"),
        },
        Alias {
            from: "failUnlessRaises",
            to: Some("assertRaises"),
        },
        Alias {
            from: "assertRegexpMatches",
            to: Some("assertRegex"),
        },
        Alias {
            from: "assertNotRegexpMatches",
            to: Some("assertNotRegex"),
        },
        Alias {
            from: "assertRaisesRegexp",
            to: Some("assertRaisesRegex"),
        },
        Alias {
            from: "assertDictContainsSubset",
            to: None,
        },
    ]
}

const ALIAS_RULE_ID: &str = "python.symbol.unittest.removed-aliases";
const ALIAS_RULE_TITLE: &str = "The deprecated unittest aliases have been removed";

#[derive(Clone, Debug)]
struct Target {
    rule_id: String,
    rename: Option<ModuleRename>,
    alias: Option<Alias>,
    usage: SourceUsage,
    finding: Finding,
}

impl PlanTarget for Target {
    fn usage(&self) -> &SourceUsage {
        &self.usage
    }
    fn finding(&self) -> &Finding {
        &self.finding
    }
}

type ModuleMatcher = UsageMatcher;

fn module_matchers(rename: ModuleRename) -> Vec<UsageMatcher> {
    vec![
        UsageMatcher::Symbol {
            language: SourceLanguage::Python,
            module: Some(rename.module.to_owned()),
            symbol: rename.from.to_owned(),
            shape: velella_ebb::types::domain::SymbolShape::Call,
            option: None,
            argument: None,
            replacement: None,
        },
        UsageMatcher::Symbol {
            language: SourceLanguage::Python,
            module: Some(rename.module.to_owned()),
            symbol: rename.from.to_owned(),
            shape: velella_ebb::types::domain::SymbolShape::Reference,
            option: None,
            argument: None,
            replacement: None,
        },
    ]
}

/// Rewrites the Python 3.12 one-to-one renames and deprecated unittest aliases.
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
    let rules = module_renames();
    let mut rule_ids: Vec<String> = rules.iter().map(|rule| rule.id.to_owned()).collect();
    rule_ids.push(ALIAS_RULE_ID.to_owned());
    let reported: IndexMap<String, Vec<Finding>> = rule_ids
        .iter()
        .map(|id| {
            (
                id.clone(),
                result
                    .findings
                    .iter()
                    .filter(|finding| finding.rule_id == *id)
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    let contracts = usage_contracts();
    let analyses = analyze_source_usage(&result.root, &contracts, None)?;
    let mut by_contract: IndexMap<String, Vec<SourceUsage>> = IndexMap::new();
    for analysis in analyses {
        by_contract.insert(analysis.contract_id, analysis.usages);
    }
    let mut targets = module_targets(&reported, &by_contract, &rules);
    targets.extend(alias_targets(&reported, &by_contract));
    let unittest_paths: IndexSet<String> = by_contract
        .get("import:unittest")
        .map(|usages| {
            usages
                .iter()
                .map(|usage| usage.location.path.clone())
                .collect()
        })
        .unwrap_or_default();
    let mut by_path = group_by_path(&targets);
    for path in &unittest_paths {
        by_path.entry(path.clone()).or_default();
    }
    plan_each_file(&by_path, |path, file_targets| {
        plan_path(
            &result.root,
            path,
            file_targets,
            unittest_paths.contains(path),
            refuse,
        )
    })
}

pub fn usage_contracts() -> Vec<SourceUsageContract> {
    let mut contracts: Vec<SourceUsageContract> = module_renames()
        .into_iter()
        .map(|rename| SourceUsageContract {
            id: format!("module:{}", rename.id),
            matchers: module_matchers(rename),
        })
        .collect();
    contracts.push(SourceUsageContract {
        id: "alias".to_owned(),
        matchers: aliases()
            .into_iter()
            .map(|alias| UsageMatcher::Symbol {
                language: SourceLanguage::Python,
                module: Some("unittest".to_owned()),
                symbol: alias.from.to_owned(),
                shape: velella_ebb::types::domain::SymbolShape::Method,
                option: None,
                argument: None,
                replacement: None,
            })
            .collect(),
    });
    contracts.push(SourceUsageContract {
        id: "import:unittest".to_owned(),
        matchers: vec![UsageMatcher::Import {
            language: SourceLanguage::Python,
            module: "unittest".to_owned(),
        }],
    });
    contracts
}

fn module_targets(
    reported: &IndexMap<String, Vec<Finding>>,
    by_contract: &IndexMap<String, Vec<SourceUsage>>,
    rules: &[ModuleRename],
) -> Vec<Target> {
    let mut targets = Vec::new();
    for rename in rules {
        let findings = reported.get(rename.id).cloned().unwrap_or_default();
        if !findings.is_empty() {
            for finding in findings {
                for usage in finding.usages.clone().unwrap_or_default() {
                    targets.push(module_target(*rename, usage, Some(finding.clone())));
                }
            }
            continue;
        }
        if let Some(usages) = by_contract.get(&format!("module:{}", rename.id)) {
            for usage in usages {
                targets.push(module_target(*rename, usage.clone(), None));
            }
        }
    }
    targets
}

fn module_target(rename: ModuleRename, usage: SourceUsage, finding: Option<Finding>) -> Target {
    let finding = finding.unwrap_or_else(|| {
        synthetic_finding(rename.id, rename.title, Severity::High, &usage, true)
    });
    Target {
        rule_id: rename.id.to_owned(),
        rename: Some(rename),
        alias: None,
        usage,
        finding,
    }
}

fn alias_targets(
    reported: &IndexMap<String, Vec<Finding>>,
    by_contract: &IndexMap<String, Vec<SourceUsage>>,
) -> Vec<Target> {
    let mut targets = Vec::new();
    let add = |usage: SourceUsage, finding: Option<Finding>, targets: &mut Vec<Target>| {
        let Some(alias) = alias_for(&usage) else {
            return;
        };
        let finding = finding.unwrap_or_else(|| {
            synthetic_finding(
                ALIAS_RULE_ID,
                ALIAS_RULE_TITLE,
                Severity::High,
                &usage,
                true,
            )
        });
        targets.push(Target {
            rule_id: ALIAS_RULE_ID.to_owned(),
            rename: None,
            alias: Some(alias),
            usage,
            finding,
        });
    };
    let findings = reported.get(ALIAS_RULE_ID).cloned().unwrap_or_default();
    if !findings.is_empty() {
        for finding in findings {
            for usage in finding.usages.clone().unwrap_or_default() {
                add(usage, Some(finding.clone()), &mut targets);
            }
        }
        return targets;
    }
    if let Some(usages) = by_contract.get("alias") {
        for usage in usages {
            add(usage.clone(), None, &mut targets);
        }
    }
    targets
}

fn alias_for(usage: &SourceUsage) -> Option<Alias> {
    let symbol = format!(
        "unittest.{}",
        usage.symbol.strip_prefix("unittest.").unwrap_or("")
    );
    let _ = symbol;
    aliases()
        .into_iter()
        .find(|alias| usage.symbol == format!("unittest.{}", alias.from))
}

fn plan_path(
    repository_root: &str,
    path: &str,
    file_targets: &[Target],
    is_unittest_path: bool,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Option<TrackedPatch>> {
    let source = match read_repository_file(repository_root, path, "source file") {
        Ok(text) => text,
        Err(reason) => {
            decline_all(file_targets, refuse, &reason);
            return Ok(None);
        }
    };
    let Some(tree) = parse_source(Grammar::Python, &source, None)? else {
        decline_all(file_targets, refuse, "The source file could not be parsed.");
        return Ok(None);
    };
    let root = tree.root_node();
    if root.has_error() {
        decline_all(file_targets, refuse, "The source file has syntax errors.");
        return Ok(None);
    }
    let index = index_file(root, &source);
    let edits = edits_for(file_targets, &index, root, &source, refuse);
    if is_unittest_path {
        let testcase = testcase_class_ids(root, &source);
        refuse_aliases_outside_testcase(path, root, &source, &testcase, refuse);
    }
    Ok(patch_for(path, &source, &dedupe(&edits), false))
}

fn edits_for(
    file_targets: &[Target],
    index: &FileIndex<'_>,
    root: Node<'_>,
    source: &str,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Vec<Edit> {
    let mut edits = Vec::new();
    for target in sort_targets(file_targets, |candidate| candidate.rule_id.clone()) {
        match rewrite_for(&target, index, root, source) {
            Ok(new_edits) => edits.extend(new_edits),
            Err(reason) => refuse(&target.finding, &reason),
        }
    }
    edits
}

struct FileIndex<'a> {
    calls_by_callee: BTreeMap<usize, Vec<Node<'a>>>,
    calls_by_method: BTreeMap<usize, Vec<Node<'a>>>,
    attributes_by_head: BTreeMap<usize, Node<'a>>,
    identifiers_by_start: BTreeMap<usize, Node<'a>>,
}

fn add_call<'a>(map: &mut BTreeMap<usize, Vec<Node<'a>>>, key: usize, call: Node<'a>) {
    map.entry(key).or_default().push(call);
}

fn index_file<'a>(root: Node<'a>, source: &str) -> FileIndex<'a> {
    let mut calls_by_callee = BTreeMap::new();
    let mut calls_by_method = BTreeMap::new();
    for call in descendants_of_type(root, &["call"]) {
        let Some(callee) = child_by_field(call, "function") else {
            continue;
        };
        let key = chain_of(callee, source)
            .map(|(head, _)| start_utf16(head, source))
            .unwrap_or_else(|| start_utf16(callee, source));
        add_call(&mut calls_by_callee, key, call);
        if callee.kind() == "attribute"
            && let Some(method) = child_by_field(callee, "attribute")
        {
            add_call(&mut calls_by_method, start_utf16(method, source), call);
        }
    }
    let mut attributes_by_head: BTreeMap<usize, Node<'a>> = BTreeMap::new();
    for node in descendants_of_type(root, &["attribute"]) {
        let Some((head, _)) = chain_of(node, source) else {
            continue;
        };
        let key = start_utf16(head, source);
        let current = attributes_by_head.get(&key);
        if current.is_none_or(|current| node.end_byte() > current.end_byte()) {
            attributes_by_head.insert(key, node);
        }
    }
    let mut identifiers_by_start = BTreeMap::new();
    for node in descendants_of_type(root, &["identifier"]) {
        identifiers_by_start.insert(start_utf16(node, source), node);
    }
    FileIndex {
        calls_by_callee,
        calls_by_method,
        attributes_by_head,
        identifiers_by_start,
    }
}

fn rewrite_for(
    target: &Target,
    index: &FileIndex<'_>,
    root: Node<'_>,
    source: &str,
) -> Result<Vec<Edit>, String> {
    let usage = &target.usage;
    let (Some(line), Some(column)) = (usage.location.line, usage.location.column) else {
        return Err("The usage has no line and column to rewrite.".to_owned());
    };
    let offset = offset_of(source, line, column);
    if offset == -1 {
        return Err("The reported line and column are not in the source file.".to_owned());
    }
    if let Some(alias) = target.alias {
        return rewrite_alias(&alias, index, offset as usize, source);
    }
    let rename = target
        .rename
        .ok_or_else(|| "missing the module rename".to_owned())?;
    rewrite_module_rename(&rename, index, root, offset as usize, source)
}

fn rewrite_alias(
    alias: &Alias,
    index: &FileIndex<'_>,
    offset: usize,
    source: &str,
) -> Result<Vec<Edit>, String> {
    let Some(candidates) = index.calls_by_method.get(&offset) else {
        return Err(format!(
            "No `{}()` method call is at the reported location.",
            alias.from
        ));
    };
    for call in candidates {
        let Some(callee) = child_by_field(*call, "function") else {
            continue;
        };
        if callee.kind() != "attribute" {
            continue;
        }
        let Some(method) = child_by_field(callee, "attribute") else {
            continue;
        };
        if node_text(method, source) != alias.from {
            continue;
        }
        let Some(to) = alias.to else {
            return Err(format!(
                "`{}()` has no replacement in Python 3.12; rewrite the assertion by hand.",
                alias.from
            ));
        };
        return Ok(vec![Edit::new(
            start_utf16(method, source),
            end_utf16(method, source),
            to,
        )]);
    }
    Err(format!(
        "No `{}()` method call is at the reported location.",
        alias.from
    ))
}

fn rewrite_module_rename(
    rename: &ModuleRename,
    index: &FileIndex<'_>,
    root: Node<'_>,
    offset: usize,
    source: &str,
) -> Result<Vec<Edit>, String> {
    if let Some(call) = index
        .calls_by_callee
        .get(&offset)
        .and_then(|calls| calls.first())
    {
        let call_access = || {
            format!(
                "The call at the reported location is not a direct `{}.{}` access.",
                rename.module, rename.from
            )
        };
        let callee = unwrap(child_by_field(*call, "function")).ok_or_else(call_access)?;
        if callee.kind() == "attribute" {
            let Some(method) = child_by_field(callee, "attribute") else {
                return Err(call_access());
            };
            if node_text(method, source) != rename.from {
                return Err(call_access());
            }
            return Ok(vec![Edit::new(
                start_utf16(method, source),
                end_utf16(method, source),
                rename.to,
            )]);
        }
        if callee.kind() == "identifier" {
            return rewrite_imported_name(rename, root, callee, source);
        }
        return Err(call_access());
    }
    let usage_access = || {
        format!(
            "The usage at the reported location is not a direct `{}.{}` access.",
            rename.module, rename.from
        )
    };
    if let Some(attribute) = index.attributes_by_head.get(&offset) {
        let Some(method) = child_by_field(*attribute, "attribute") else {
            return Err(usage_access());
        };
        if node_text(method, source) != rename.from {
            return Err(usage_access());
        }
        return Ok(vec![Edit::new(
            start_utf16(method, source),
            end_utf16(method, source),
            rename.to,
        )]);
    }
    if let Some(identifier) = index.identifiers_by_start.get(&offset) {
        return rewrite_imported_name(rename, root, *identifier, source);
    }
    Err(usage_access())
}

fn rewrite_imported_name(
    rename: &ModuleRename,
    root: Node<'_>,
    identifier: Node<'_>,
    source: &str,
) -> Result<Vec<Edit>, String> {
    if node_text(identifier, source) != rename.from {
        return Err(format!(
            "The name is used through the local binding `{}`, not a direct `{}.{}` name.",
            node_text(identifier, source),
            rename.module,
            rename.from
        ));
    }
    let imports = direct_imports_for(root, rename, source);
    if imports.is_empty() {
        return Err(format!(
            "`{}` is not bound by a direct `from {} import {}` statement, so the codemod cannot rename it exactly.",
            rename.from, rename.module, rename.from
        ));
    }
    let mut edits = vec![Edit::new(
        start_utf16(identifier, source),
        end_utf16(identifier, source),
        rename.to,
    )];
    edits.extend(imports);
    Ok(edits)
}

/// The imported-name nodes of every `from module import name` statement that binds the removed name.
pub fn direct_imports_for(root: Node<'_>, rename: &ModuleRename, source: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    for statement in descendants_of_type(root, &["import_from_statement"]) {
        let Some(module) = child_by_field(statement, "module_name") else {
            continue;
        };
        if node_text(module, source) != rename.module {
            continue;
        }
        for child in named_child_nodes(statement) {
            if child.id() == module.id() {
                continue;
            }
            if child.kind() == "dotted_name" && node_text(child, source) == rename.from {
                edits.push(Edit::new(
                    start_utf16(child, source),
                    end_utf16(child, source),
                    rename.to,
                ));
            } else if child.kind() == "aliased_import"
                && let Some(aliased) = child_by_field(child, "name")
                && node_text(aliased, source) == rename.from
            {
                edits.push(Edit::new(
                    start_utf16(aliased, source),
                    end_utf16(aliased, source),
                    rename.to,
                ));
            }
        }
    }
    edits
}

/// Every alias-named method call in a file that imports unittest but is not inside a TestCase subclass is refused.
pub fn refuse_aliases_outside_testcase(
    path: &str,
    root: Node<'_>,
    source: &str,
    testcase: &HashSet<usize>,
    refuse: &mut dyn FnMut(&Finding, &str),
) {
    let lines = split_lines(source);
    let bindings = unittest_bindings(root, source);
    for node in descendants_of_type(root, &["call"]) {
        let Some(callee) = child_by_field(node, "function") else {
            continue;
        };
        let Some(alias) = alias_named(callee, &bindings, source) else {
            continue;
        };
        if inside_testcase(callee, testcase) {
            continue;
        }
        let name = if callee.kind() == "attribute" {
            child_by_field(callee, "attribute")
        } else {
            Some(callee)
        };
        let Some(name) = name else {
            continue;
        };
        let (line, column) = locate(source, start_utf16(name, source));
        let usage = SourceUsage {
            kind: SourceUsageKind::Symbol,
            language: SourceLanguage::Python,
            symbol: format!("unittest.{}", alias.from),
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
        let finding = synthetic_finding(
            ALIAS_RULE_ID,
            ALIAS_RULE_TITLE,
            Severity::High,
            &usage,
            true,
        );
        refuse(
            &finding,
            &format!(
                "The `{}()` call is not inside a class that subclasses unittest.TestCase, so it is not one of the removed TestCase aliases.",
                alias.from
            ),
        );
    }
}

struct UnittestBindings {
    modules: IndexSet<String>,
    names: IndexMap<String, String>,
    star: bool,
}

fn unittest_bindings(root: Node<'_>, source: &str) -> UnittestBindings {
    let mut bindings = UnittestBindings {
        modules: IndexSet::new(),
        names: IndexMap::new(),
        star: false,
    };
    for statement in descendants_of_type(root, &["import_statement"]) {
        bind_module_import(statement, &mut bindings, source);
    }
    for statement in descendants_of_type(root, &["import_from_statement"]) {
        bind_name_import(statement, &mut bindings, source);
    }
    bindings
}

fn bind_module_import(statement: Node<'_>, bindings: &mut UnittestBindings, source: &str) {
    for child in named_child_nodes(statement) {
        if child.kind() == "dotted_name"
            && module_matches(node_text(child, source), "unittest")
            && let Some(first) = node_text(child, source).split('.').next()
        {
            bindings.modules.insert(first.to_owned());
        }
        if child.kind() == "aliased_import"
            && let (Some(name), Some(alias)) = (
                child_by_field(child, "name"),
                child_by_field(child, "alias"),
            )
            && module_matches(node_text(name, source), "unittest")
        {
            bindings.modules.insert(node_text(alias, source).to_owned());
        }
    }
}

fn bind_name_import(statement: Node<'_>, bindings: &mut UnittestBindings, source: &str) {
    let Some(module) = child_by_field(statement, "module_name") else {
        return;
    };
    if !module_matches(node_text(module, source), "unittest") {
        return;
    }
    for child in named_child_nodes(statement) {
        if child.id() == module.id() {
            continue;
        }
        bind_imported_name(child, bindings, source);
    }
}

fn bind_imported_name(child: Node<'_>, bindings: &mut UnittestBindings, source: &str) {
    if child.kind() == "wildcard_import" {
        bindings.star = true;
    } else if child.kind() == "dotted_name" {
        let text = node_text(child, source).to_owned();
        bindings.names.insert(text.clone(), text);
    } else if child.kind() == "aliased_import"
        && let (Some(name), Some(alias)) = (
            child_by_field(child, "name"),
            child_by_field(child, "alias"),
        )
    {
        bindings.names.insert(
            node_text(alias, source).to_owned(),
            node_text(name, source).to_owned(),
        );
    }
}

fn alias_named(callee: Node<'_>, bindings: &UnittestBindings, source: &str) -> Option<Alias> {
    if callee.kind() == "attribute" {
        let method = child_by_field(callee, "attribute")?;
        let name = node_text(method, source);
        return aliases()
            .into_iter()
            .find(|candidate| candidate.from == name);
    }
    if callee.kind() != "identifier" {
        return None;
    }
    let text = node_text(callee, source);
    if let Some(imported) = bindings.names.get(text) {
        return aliases()
            .into_iter()
            .find(|candidate| candidate.from == imported);
    }
    if bindings.star {
        return aliases()
            .into_iter()
            .find(|candidate| candidate.from == text);
    }
    None
}

/// The ids of the class definitions whose direct bases include unittest.TestCase, TestCase, or an alias of it.
pub fn testcase_class_ids(root: Node<'_>, source: &str) -> HashSet<usize> {
    let bindings = unittest_bindings(root, source);
    let mut ids = HashSet::new();
    for node in descendants_of_type(root, &["class_definition"]) {
        let Some(superclasses) = child_by_field(node, "superclasses") else {
            continue;
        };
        if named_child_nodes(superclasses)
            .into_iter()
            .any(|base| is_testcase_base(base, &bindings, source))
        {
            ids.insert(node.id());
        }
    }
    ids
}

fn is_testcase_base(node: Node<'_>, bindings: &UnittestBindings, source: &str) -> bool {
    if node.kind() == "identifier" {
        let text = node_text(node, source);
        return bindings.names.get(text).map(String::as_str) == Some("TestCase")
            || (bindings.star && text == "TestCase");
    }
    if node.kind() != "attribute" {
        return false;
    }
    let Some((head, path)) = chain_of(node, source) else {
        return false;
    };
    if path.last().map(String::as_str) != Some("TestCase") {
        return false;
    }
    let _ = head;
    path.first()
        .is_some_and(|first| bindings.modules.contains(first))
}

fn inside_testcase(node: Node<'_>, testcase: &HashSet<usize>) -> bool {
    let mut current = node.parent();
    while let Some(parent) = current {
        if parent.kind() == "class_definition" {
            return testcase.contains(&parent.id());
        }
        current = parent.parent();
    }
    false
}

/// `a`, `a.b.c`, and `(a).b` as a head identifier plus attribute names.
pub fn chain_of<'a>(node: Node<'a>, source: &str) -> Option<(Node<'a>, Vec<String>)> {
    match node.kind() {
        "identifier" => Some((node, vec![node_text(node, source).to_owned()])),
        "attribute" => {
            let object = child_by_field(node, "object")?;
            let attribute = child_by_field(node, "attribute")?;
            if attribute.kind() != "identifier" {
                return None;
            }
            let (head, mut path) = chain_of(object, source)?;
            path.push(node_text(attribute, source).to_owned());
            Some((head, path))
        }
        "parenthesized_expression" => {
            let inner = node.named_child(0)?;
            chain_of(inner, source)
        }
        _ => None,
    }
}

pub fn unwrap(node: Option<Node<'_>>) -> Option<Node<'_>> {
    let mut current = node?;
    while current.kind() == "parenthesized_expression" {
        match current.named_child(0) {
            Some(inner) => current = inner,
            None => break,
        }
    }
    Some(current)
}

pub fn module_matches(actual: &str, expected: &str) -> bool {
    actual == expected || actual.starts_with(&format!("{expected}."))
}

pub fn dedupe(edits: &[Edit]) -> Vec<Edit> {
    let mut seen: HashSet<String> = HashSet::new();
    edits
        .iter()
        .filter(|edit| {
            let key = format!("{}:{}:{}", edit.start, edit.end, edit.replacement);
            seen.insert(key)
        })
        .cloned()
        .collect()
}

#[allow(dead_code)]
fn module_matcher_type(_: ModuleMatcher) {}
#[allow(dead_code)]
fn collation_probe(left: &str, right: &str) -> std::cmp::Ordering {
    let _ = required(None::<()>, "x");
    locale_compare(left, right)
}
