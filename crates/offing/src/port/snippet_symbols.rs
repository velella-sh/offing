//! Port of `src/snippet-symbols.ts`.

use std::collections::HashSet;

use indexmap::IndexMap;
use serde_json::Value;
use velella_ebb::registry::validate_registry_v2;
use velella_ebb::types::domain::UsageMatcher;

use crate::port::ebb_data::get_active_data;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::snippet_runtime::{
    SnippetProjectFile, snippet_runtime_summary, snippet_target_declarations,
};
use crate::port::source_files::language_for;
use crate::port::usage::file_scan::SourceFile;
use crate::port::usage::module_matches::module_matches;
use crate::port::usage::parsers::{analyze_guard_symbols, parsed_usages};
use crate::types::{
    Confidence, EvidenceSource, Finding, MigrationGuidance, ReplacementRequirements, Severity,
    SourceLanguage, SourceLocation, SourceUsageContract,
};

fn detector_by_registry(registry: &str) -> Option<&'static str> {
    Some(match registry {
        "nodejs" => "npm",
        "python" => "python",
        "go" => "go",
        "java" => "java",
        "dotnet" => "dotnet",
        _ => return None,
    })
}

fn registry_by_language(language: &SourceLanguage) -> Option<&'static str> {
    Some(match language {
        SourceLanguage::Javascript | SourceLanguage::Typescript => "nodejs",
        SourceLanguage::Python => "python",
        SourceLanguage::Go => "go",
        SourceLanguage::Java => "java",
        SourceLanguage::Csharp => "dotnet",
        _ => return None,
    })
}

/// ```typescript
/// usageRules(registry: Registry): Promise<RegistryV2Rule[]>
/// ```
pub fn usage_rules(registry: &str) -> CoreResult<Vec<Value>> {
    let active = get_active_data()?;
    let document = active.read(&format!("registry/{registry}.json"))?;
    validate_registry_v2(&document).map_err(|error| JsError::error(error.message))?;
    let rules = document
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(rules
        .into_iter()
        .filter(|rule| {
            let event = rule.get("event").and_then(Value::as_str);
            let has_usage = rule
                .get("usage")
                .and_then(Value::as_array)
                .is_some_and(|usage| !usage.is_empty());
            matches!(event, Some("deprecated" | "removed")) && has_usage
        })
        .collect())
}

/// ```typescript
/// symbolFinding(rule: RegistryV2Rule, location: SourceLocation, registry: Registry): Finding
/// ```
pub fn symbol_finding(
    rule: &Value,
    location: &SourceLocation,
    registry: &str,
) -> CoreResult<Finding> {
    let id = rule
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| JsError::type_error("rule field `id` must be a string"))?;
    let line = location
        .line
        .map(js_number)
        .unwrap_or_else(|| "undefined".into());
    let column = location
        .column
        .map(js_number)
        .unwrap_or_else(|| "undefined".into());
    let title = rule
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let summary = rule
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let severity: Severity =
        serde_json::from_value(rule.get("severity").cloned().unwrap_or(Value::Null))
            .map_err(|error| JsError::type_error(error.to_string()))?;
    let sources: Vec<EvidenceSource> = serde_json::from_value(
        rule.get("sources")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new())),
    )
    .map_err(|error| JsError::type_error(error.to_string()))?;
    let replacement = rule
        .get("replacement")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let deadline = rule
        .get("deadline")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let migration: Option<MigrationGuidance> = rule
        .get("migration")
        .filter(|value| !value.is_null())
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| JsError::type_error(error.to_string()))?;
    let requires: Option<ReplacementRequirements> = rule
        .get("requires")
        .filter(|value| !value.is_null())
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| JsError::type_error(error.to_string()))?;
    let detector = detector_by_registry(registry)
        .ok_or_else(|| JsError::error(format!("unknown registry {registry}")))?;
    Ok(Finding {
        id: format!("{id}:{}:{line}:{column}", location.path),
        rule_id: id.to_owned(),
        detector: detector.into(),
        title,
        summary,
        severity,
        confidence: Confidence::Exact,
        location: location.clone(),
        dependency_path: None,
        replacement,
        requires,
        deadline,
        support: None,
        sources,
        advisory_ids: None,
        usages: None,
        impact: None,
        migration,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

/// ```typescript
/// guardFindings(path: string, content: string, language: SourceLanguage, registry: RuntimeRegistry, rules: readonly RegistryV2Rule[], project?: SnippetProjectFile): Promise<Finding[]>
/// ```
pub fn guard_findings(
    path: &str,
    content: &str,
    language: &SourceLanguage,
    registry: &str,
    rules: &[Value],
    project: Option<&SnippetProjectFile>,
) -> CoreResult<Vec<Finding>> {
    let Some(symbols) = analyze_guard_symbols(path, content)? else {
        return Ok(Vec::new());
    };
    let declarations = match project {
        Some(project) => snippet_target_declarations(language, project)?,
        None => Vec::new(),
    };
    let mut findings: IndexMap<String, Finding> = IndexMap::new();
    for rule in rules {
        let runtime = match project {
            Some(project) => snippet_runtime_summary(registry, rule, &project.path, &declarations)?,
            None => None,
        };
        let usage = rule
            .get("usage")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for matcher in usage {
            let matcher_language = matcher.get("language").and_then(Value::as_str);
            if matcher_language != Some(language.as_str()) {
                continue;
            }
            let kind = matcher
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let positions: Vec<(f64, f64)> = if kind == "import" {
                let module = matcher
                    .get("module")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                symbols
                    .imports
                    .iter()
                    .filter(|import| module_matches(&import.module, module, language))
                    .map(|import| (import.position.line, import.position.column))
                    .collect()
            } else if kind == "call" {
                let module = matcher
                    .get("module")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let targets: Vec<String> = matcher
                    .get("targets")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                symbols
                    .invocations
                    .iter()
                    .filter(|invocation| {
                        targets.iter().any(|target| {
                            invocation
                                .candidates
                                .contains(&format!("{module}.{target}"))
                        })
                    })
                    .map(|invocation| (invocation.position.line, invocation.position.column))
                    .collect()
            } else {
                Vec::new()
            };
            for (line, column) in positions {
                let location = SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: Some(column),
                    json_pointer: None,
                };
                let mut finding = symbol_finding(rule, &location, registry)?;
                if let Some(runtime) = &runtime {
                    finding.summary = format!("{} {runtime}", finding.summary);
                }
                findings.insert(finding.id.clone(), finding);
            }
        }
    }
    Ok(findings.into_values().collect())
}

fn location_suffix(location: &SourceLocation) -> String {
    format!(
        "{}:{}:{}",
        location.path,
        location
            .line
            .map(js_number)
            .unwrap_or_else(|| "undefined".into()),
        location
            .column
            .map(js_number)
            .unwrap_or_else(|| "undefined".into())
    )
}

/// ```typescript
/// withoutSuperseded(findings: Finding[]): Finding[]
/// ```
pub fn without_superseded(findings: &[Finding]) -> Vec<Finding> {
    let ids: HashSet<String> = findings.iter().map(|finding| finding.id.clone()).collect();
    findings
        .iter()
        .filter(|finding| {
            let superseded = format!(
                "{}.removed:{}",
                finding.rule_id,
                location_suffix(&finding.location)
            );
            !ids.contains(&superseded)
        })
        .cloned()
        .collect()
}

/// ```typescript
/// snippetSymbolFindings(path: string, content: string, event?: "removed", project?: SnippetProjectFile): Promise<Finding[]>
/// ```
pub fn snippet_symbol_findings(
    path: &str,
    content: &str,
    event: Option<&str>,
    project: Option<&SnippetProjectFile>,
) -> CoreResult<Vec<Finding>> {
    let Some(language) = language_for(path)? else {
        return Ok(Vec::new());
    };
    let Some(registry) = registry_by_language(&language) else {
        return Ok(Vec::new());
    };
    let candidates = usage_rules(registry)?;
    let rules: Vec<Value> = match event {
        Some(event) => candidates
            .into_iter()
            .filter(|rule| rule.get("event").and_then(Value::as_str) == Some(event))
            .collect(),
        None => candidates,
    };
    if registry != "nodejs" && registry != "python" {
        return guard_findings(path, content, &language, registry, &rules, project)
            .map(|findings| without_superseded(&findings));
    }
    let mut contracts = Vec::new();
    for rule in &rules {
        let id = rule
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let matchers: Vec<UsageMatcher> = serde_json::from_value(
            rule.get("usage")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new())),
        )
        .map_err(|error| JsError::type_error(error.to_string()))?;
        contracts.push(SourceUsageContract { id, matchers });
    }
    let file = SourceFile {
        path: path.to_owned(),
        absolute_path: path.to_owned(),
        language,
    };
    let matches = parsed_usages(&file, content, &contracts)?;
    let mut findings = Vec::new();
    for rule in &rules {
        let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or_default();
        let Some(matches) = &matches else {
            continue;
        };
        let Some(usages) = matches.by_contract.get(rule_id) else {
            continue;
        };
        for usage in usages {
            findings.push(symbol_finding(rule, &usage.location, registry)?);
        }
    }
    Ok(without_superseded(&findings))
}
