//! Port of `src/detectors/npm/index.ts`.

use crate::port::detectors::npm::lockfiles::index::collect_lock_data;
use crate::port::detectors::npm::project::{
    NpmProject, binary_bun_lock_reference, load_npm_project,
};
use crate::port::detectors::npm::rules::{
    MatchedPackageRule, load_node_rules, load_package_rules, match_package_rules,
    matched_rule_finding, unmeasured_mentions,
};
use crate::port::detectors::npm::runtime::{
    judge_runtime_declarations, runtime_findings, runtime_rule_context, tool_runtime_declarations,
};
use crate::port::detectors::npm::scripts::scan_scripts_with_rules;
use crate::port::detectors::package_support::{
    DeferredMasking, DeferredSourceUsage, MaskingBoundary, SourceUsageBoundary, resolve_path,
};
use crate::port::detectors::read_optional::read_optional;
use crate::port::ebb_data::load_data_file;
use crate::port::required::{CoreResult, JsError};
use crate::port::workspaces::discover_npm_workspaces;
use crate::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorUnclassifiedReference,
    SourceLocation, SourceUsage, SourceUsageContract,
};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub struct NpmRules {
    pub package: Vec<Value>,
    pub node: Vec<Value>,
    pub deno: Vec<Value>,
}

pub fn load_deno_rules() -> CoreResult<Vec<Value>> {
    let data = load_data_file("registry/deno.json")?;
    Ok(data
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

pub fn load_all_rules() -> CoreResult<NpmRules> {
    Ok(NpmRules {
        package: load_package_rules()?,
        node: load_node_rules()?,
        deno: load_deno_rules()?,
    })
}

fn unclassified_from_usage_skips(skips: &[String]) -> Vec<DetectorUnclassifiedReference> {
    skips
        .iter()
        .map(|detail| {
            let separator = detail.find(": ");
            let path = match separator {
                Some(index) => &detail[..index],
                None => detail.as_str(),
            };
            let reason = match separator {
                Some(index) => &detail[index + 2..],
                None => detail.as_str(),
            };
            DetectorUnclassifiedReference {
                component: "source-usage".to_owned(),
                reference: if path.is_empty() {
                    detail.clone()
                } else {
                    path.to_owned()
                },
                reason: reason.to_owned(),
                location: SourceLocation {
                    path: if path.is_empty() {
                        ".".to_owned()
                    } else {
                        path.to_owned()
                    },
                    line: Some(1.0),
                    column: None,
                    json_pointer: None,
                },
            }
        })
        .collect()
}

fn scan_runtime_pins_only(root: &str, node_rules: &[Value]) -> CoreResult<DetectorAnalysis> {
    let mut unclassified = Vec::new();
    let declarations = tool_runtime_declarations(root, "", &mut unclassified)?;
    if declarations.is_empty() {
        return Ok(DetectorAnalysis {
            findings: Vec::new(),
            unclassified,
        });
    }
    let context = runtime_rule_context(node_rules);
    let mut seen = HashSet::new();
    let findings =
        judge_runtime_declarations(root, &declarations, node_rules, &context, &mut seen)?;
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

fn npm_runtime_findings(
    root: &str,
    has_root: bool,
    projects: &[NpmProject],
    rules: &NpmRules,
    unclassified: &mut Vec<DetectorUnclassifiedReference>,
) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    let mut seen = HashSet::new();
    let context = runtime_rule_context(&rules.node);
    if has_root {
        for project in projects {
            findings.extend(runtime_findings(
                root,
                Some(project),
                &rules.node,
                &context,
                &mut seen,
                unclassified,
                &rules.deno,
            )?);
        }
    } else {
        findings.extend(runtime_findings(
            root,
            None,
            &rules.node,
            &context,
            &mut seen,
            unclassified,
            &rules.deno,
        )?);
        for project in projects {
            findings.extend(runtime_findings(
                root,
                Some(project),
                &rules.node,
                &context,
                &mut seen,
                unclassified,
                &rules.deno,
            )?);
        }
    }
    Ok(findings)
}

fn usage_matchers(rule: &Value) -> CoreResult<Vec<crate::types::UsageMatcher>> {
    let Some(usage) = rule.get("usage").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    usage
        .iter()
        .cloned()
        .map(|value| {
            serde_json::from_value(value).map_err(|error| JsError::error(error.to_string()))
        })
        .collect()
}

fn analyze_manifests(
    context: &DetectorContext,
    rules: &NpmRules,
    usage: &dyn SourceUsageBoundary,
) -> CoreResult<DetectorAnalysis> {
    let root = &context.root;
    let root_manifest = read_optional(&resolve_path(root, &["package.json"]))?;
    let workspace_directories = discover_npm_workspaces(root)?;
    if root_manifest.as_deref().is_none_or(|text| text.is_empty())
        && workspace_directories.is_empty()
    {
        return scan_runtime_pins_only(root, &rules.node);
    }
    let mut unclassified = Vec::new();
    if read_optional(&resolve_path(root, &["bun.lockb"]))?.is_some() {
        unclassified.push(binary_bun_lock_reference("bun.lockb"));
    }
    let root_lock = collect_lock_data(root)?;
    let mut projects = Vec::new();
    let mut directories = vec![String::new()];
    directories.extend(workspace_directories);
    for directory in &directories {
        if let Some(project) = load_npm_project(
            root,
            directory,
            root_manifest.as_deref(),
            &root_lock,
            &mut unclassified,
        )? {
            projects.push(project);
        }
    }
    let has_root = root_manifest
        .as_deref()
        .is_some_and(|text| !text.is_empty());
    let mut findings = npm_runtime_findings(root, has_root, &projects, rules, &mut unclassified)?;
    let mut matched: Vec<MatchedPackageRule> = Vec::new();
    for project in &projects {
        matched.extend(match_package_rules(project, &rules.package)?);
    }
    let mut seen_ids = HashSet::new();
    let mut matched_rules = Vec::new();
    for item in &matched {
        let id = item
            .rule
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if seen_ids.insert(id) {
            matched_rules.push(item.rule.clone());
        }
    }
    let mut contracts = Vec::new();
    for rule in &matched_rules {
        contracts.push(SourceUsageContract {
            id: rule
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            matchers: usage_matchers(rule)?,
        });
    }
    let (analyses, skips) = if contracts.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        usage.analyze_with_skips(root, &contracts, Some(&json!({"skips": []})))?
    };
    unclassified.extend(unclassified_from_usage_skips(&skips));
    let mut usages_by_rule: HashMap<String, Vec<SourceUsage>> = HashMap::new();
    for analysis in analyses {
        usages_by_rule.insert(analysis.contract_id, analysis.usages);
    }
    let project_directories: Vec<String> = projects
        .iter()
        .map(|project| project.directory.clone())
        .collect();
    let mentioned =
        unmeasured_mentions(root, &matched, &usages_by_rule, &project_directories, None)?;
    for item in &matched {
        findings.push(matched_rule_finding(
            root,
            item,
            &usages_by_rule,
            &project_directories,
            &mentioned,
        )?);
    }
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn analyze_with_rules(
    context: &DetectorContext,
    rules: &NpmRules,
    usage: &dyn SourceUsageBoundary,
    masking: &dyn MaskingBoundary,
) -> CoreResult<DetectorAnalysis> {
    let manifests = analyze_manifests(context, rules, usage)?;
    let scripts = scan_scripts_with_rules(&context.root, masking, || Ok(rules.package.clone()))?;
    let mut findings = manifests.findings;
    findings.extend(scripts.findings);
    let mut unclassified = manifests.unclassified;
    unclassified.extend(scripts.unclassified);
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn npm_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    Ok(npm_detector_analyze(context)?.findings)
}

pub fn npm_detector_analyze(context: &DetectorContext) -> CoreResult<DetectorAnalysis> {
    let rules = load_all_rules()?;
    analyze_with_rules(context, &rules, &DeferredSourceUsage, &DeferredMasking)
}

pub fn npm_detector_inputs() -> Value {
    json!({
        "fileNames": [
            "package.json",
            "package-lock.json",
            "npm-shrinkwrap.json",
            "pnpm-lock.yaml",
            "yarn.lock",
            "bun.lock",
            "bun.lockb",
            ".nvmrc",
            ".node-version",
            ".tool-versions",
            "mise.toml",
            ".mise.toml",
            "pnpm-workspace.yaml",
            "lerna.json",
            ".eslintrc",
            ".babelrc",
            ".postcssrc",
            ".mocharc",
            ".swcrc",
        ],
        "sourceExtensions": [
            ".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx", ".mts", ".cts", ".json", ".yaml",
            ".yml", ".vue", ".svelte", ".astro",
        ],
    })
}

pub fn npm_detector_new(load_rules: Option<&Value>) -> CoreResult<Value> {
    let _ = load_rules;
    Ok(json!({
        "apiVersion": crate::port::sdk::DETECTOR_API_VERSION,
        "version": "5",
        "id": "npm",
        "inputs": npm_detector_inputs(),
    }))
}
