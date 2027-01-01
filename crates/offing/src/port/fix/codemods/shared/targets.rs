//! Port of `src/fix/codemods/shared/targets.ts`.

use indexmap::IndexMap;

use crate::port::fix::codemods::shared::plan::PlanTarget;
use crate::port::required::{CoreResult, js_number};
use crate::port::source_usage::analyze_source_usage;
use crate::types::{
    Confidence, Finding, ScanResult, Severity, SourceLanguage, SourceLocation, SourceUsage,
    SourceUsageContract, SourceUsageKind, UsageMatcher,
};

/// A rule, one usage it covers, and the finding a refusal is reported against.
#[derive(Clone, Debug)]
pub struct UsageTarget<Rule> {
    pub rule: Rule,
    pub usage: SourceUsage,
    pub finding: Finding,
}

impl<Rule> PlanTarget for UsageTarget<Rule> {
    fn usage(&self) -> &SourceUsage {
        &self.usage
    }

    fn finding(&self) -> &Finding {
        &self.finding
    }
}

/// What one analysis pass found: the rule targets and every contract the pass read.
pub struct TargetAnalysis<Rule> {
    pub targets: Vec<UsageTarget<Rule>>,
    pub contracts: IndexMap<String, Vec<SourceUsage>>,
}

/// A finding for a symbol-only rule the scan did not report, named after the usage it covers.
pub fn synthetic_finding(
    rule_id: &str,
    title: &str,
    severity: Severity,
    usage: &SourceUsage,
    column_in_id: bool,
) -> Finding {
    let line = usage.location.line.unwrap_or(1.0);
    let column = if column_in_id {
        format!(":{}", js_number(usage.location.column.unwrap_or(1.0)))
    } else {
        String::new()
    };
    Finding {
        id: format!(
            "{}:{}:{}{}",
            rule_id,
            usage.location.path,
            js_number(line),
            column
        ),
        rule_id: rule_id.to_owned(),
        detector: "codemod".to_owned(),
        title: title.to_owned(),
        summary: String::new(),
        severity,
        confidence: Confidence::Exact,
        location: usage.location.clone(),
        dependency_path: None,
        replacement: None,
        requires: None,
        deadline: None,
        support: None,
        sources: Vec::new(),
        advisory_ids: None,
        usages: None,
        impact: None,
        migration: None,
        effort: None,
        packages: None,
        affected_packages: None,
    }
}

/// Lists a place a codemod that no finding drives left as written.
pub fn refusal_at(
    refuse: &mut dyn FnMut(&Finding, &str),
    rule_id: &str,
    title: &str,
    severity: Severity,
    language: SourceLanguage,
    location: SourceLocation,
    reason: &str,
) {
    let usage = SourceUsage {
        kind: SourceUsageKind::Symbol,
        language,
        symbol: rule_id.to_owned(),
        location,
        excerpt: String::new(),
    };
    let finding = synthetic_finding(rule_id, title, severity, &usage, true);
    refuse(&finding, reason);
}

/// Pairs each rule with the findings the scan reported, falling back to usage analysis for unreported rules.
#[allow(clippy::too_many_arguments)]
pub fn analyze_targets<Rule: Clone>(
    result: &ScanResult,
    rules: &[Rule],
    rule_id: impl Fn(&Rule) -> String,
    matchers: impl Fn(&Rule) -> Vec<UsageMatcher>,
    contract_id: impl Fn(&Rule) -> String,
    finding: impl Fn(&Rule, &SourceUsage) -> Finding,
    extra_contracts: Vec<SourceUsageContract>,
) -> CoreResult<TargetAnalysis<Rule>> {
    let mut reported: IndexMap<String, Vec<Finding>> = IndexMap::new();
    for rule in rules {
        let id = rule_id(rule);
        let findings: Vec<Finding> = result
            .findings
            .iter()
            .filter(|item| item.rule_id == id)
            .cloned()
            .collect();
        reported.insert(id, findings);
    }
    let mut contracts: Vec<SourceUsageContract> = Vec::new();
    for rule in rules {
        let id = rule_id(rule);
        if reported.get(&id).is_none_or(Vec::is_empty) {
            contracts.push(SourceUsageContract {
                id: contract_id(rule),
                matchers: matchers(rule),
            });
        }
    }
    contracts.extend(extra_contracts);
    let analyses = if contracts.is_empty() {
        Vec::new()
    } else {
        analyze_source_usage(&result.root, &contracts, None)?
    };
    let mut by_contract: IndexMap<String, Vec<SourceUsage>> = IndexMap::new();
    for analysis in analyses {
        by_contract.insert(analysis.contract_id, analysis.usages);
    }
    let mut targets = Vec::new();
    for rule in rules {
        let id = rule_id(rule);
        let findings = reported.get(&id).cloned().unwrap_or_default();
        if !findings.is_empty() {
            for item in findings {
                for usage in item.usages.clone().unwrap_or_default() {
                    targets.push(UsageTarget {
                        rule: rule.clone(),
                        usage,
                        finding: item.clone(),
                    });
                }
            }
            continue;
        }
        if let Some(usages) = by_contract.get(&contract_id(rule)) {
            for usage in usages {
                targets.push(UsageTarget {
                    rule: rule.clone(),
                    usage: usage.clone(),
                    finding: finding(rule, usage),
                });
            }
        }
    }
    Ok(TargetAnalysis {
        targets,
        contracts: by_contract,
    })
}
