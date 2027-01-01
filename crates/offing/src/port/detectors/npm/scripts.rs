//! Port of `src/detectors/npm/scripts.ts`.

use crate::port::detectors::npm::lockfiles::shared::empty_lock_data;
use crate::port::detectors::npm::project::NpmProject;
use crate::port::detectors::npm::rules::{
    MatchedPackageRule, load_package_rules, match_package_rules,
};
use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::npm::specifiers::{ImportSpecifier, import_specifiers_with};
use crate::port::detectors::package_support::{
    MaskingBoundary, impact_for, js_number, optional_truthy,
};
use crate::port::required::{CoreResult, js_trim};
use crate::port::source_files::source_file_entries;
use crate::types::{
    Confidence, DetectorAnalysis, DetectorFinding, DetectorUnclassifiedReference, EvidenceSource,
    MigrationGuidance, ReplacementRequirements, Severity, SourceLocation, SourceUsage,
    SourceUsageKind,
};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static SKIPPED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)(?:fixtures|__fixtures__|testdata|vendor)/").expect("skipped")
});
static LITERAL_HINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"["'`](?:npm|jsr):"#).expect("literal hint"));

fn specifier_finding(
    matched: &MatchedPackageRule,
    specifier: &ImportSpecifier,
    file: &Value,
    excerpt: &str,
) -> CoreResult<DetectorFinding> {
    let rule = &matched.rule;
    let rule_id = rule.get("id").and_then(Value::as_str).unwrap_or("");
    let package = rule.get("package").and_then(Value::as_str).unwrap_or("");
    let path = file.get("path").and_then(Value::as_str).unwrap_or("");
    let language: crate::types::SourceLanguage =
        serde_json::from_value(file.get("language").cloned().unwrap_or(Value::Null))
            .map_err(|error| crate::port::required::JsError::error(error.to_string()))?;
    let usage = SourceUsage {
        kind: SourceUsageKind::Import,
        language,
        symbol: specifier.text.clone(),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(specifier.line),
            column: Some(specifier.column),
            json_pointer: None,
        },
        excerpt: excerpt.to_owned(),
    };
    let confidence = if semver_shim::valid(&matched.range).is_some() {
        None
    } else {
        Some(Confidence::Range)
    };
    let severity: Severity =
        serde_json::from_value(rule.get("severity").cloned().unwrap_or(Value::Null))
            .map_err(|error| crate::port::required::JsError::error(error.to_string()))?;
    let sources: Vec<EvidenceSource> = serde_json::from_value(
        rule.get("sources")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())),
    )
    .map_err(|error| crate::port::required::JsError::error(error.to_string()))?;
    Ok(DetectorFinding {
        id: format!("{rule_id}:{path}:{}", js_number(specifier.line)),
        rule_id: rule_id.to_owned(),
        title: rule
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        summary: format!(
            "{package} is imported as {}. {}",
            specifier.text,
            rule.get("summary").and_then(Value::as_str).unwrap_or("")
        ),
        severity,
        confidence,
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(specifier.line),
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: optional_truthy(rule, "replacement")?,
        requires: optional_truthy::<ReplacementRequirements>(rule, "requires")?,
        deadline: optional_truthy(rule, "deadline")?,
        support: None,
        sources,
        advisory_ids: None,
        usages: Some(vec![usage.clone()]),
        impact: Some(impact_for(&[usage])),
        migration: optional_truthy::<MigrationGuidance>(rule, "migration")?,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

fn findings_for(
    specifier: &ImportSpecifier,
    rules: &[Value],
    file: &Value,
    excerpt: &str,
) -> CoreResult<Vec<DetectorFinding>> {
    let range = if specifier.range.is_empty() {
        "*"
    } else {
        specifier.range.as_str()
    };
    let manifest = json!({"dependencies": {specifier.name.clone(): range}});
    let project = NpmProject {
        directory: file
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        manifest_path: file
            .get("absolutePath")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        contents: String::new(),
        manifest,
        resolved: Default::default(),
        graph: empty_lock_data().graph,
    };
    let matched = match_package_rules(&project, rules)?;
    matched
        .iter()
        .map(|item| specifier_finding(item, specifier, file, excerpt))
        .collect()
}

pub fn scan_scripts_with_rules(
    root: &str,
    masking: &dyn MaskingBoundary,
    mut load_rules: impl FnMut() -> CoreResult<Vec<Value>>,
) -> CoreResult<DetectorAnalysis> {
    let mut findings = Vec::new();
    let mut unclassified = Vec::new();
    let mut rules: Option<Vec<Value>> = None;
    let files = source_file_entries(
        root,
        &json!({"include": ["javascript", "typescript"], "stopAtFirst": false}),
        None,
    )?;
    for file in files.as_array().cloned().unwrap_or_default() {
        let path = file.get("path").and_then(Value::as_str).unwrap_or("");
        if SKIPPED.is_match(path) {
            continue;
        }
        let absolute = file
            .get("absolutePath")
            .and_then(Value::as_str)
            .unwrap_or("");
        let source = std::fs::read(absolute)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        if !LITERAL_HINT.is_match(&source) {
            continue;
        }
        let lines: Vec<&str> = source.split('\n').collect();
        let language: crate::types::SourceLanguage =
            serde_json::from_value(file.get("language").cloned().unwrap_or(Value::Null))
                .map_err(|error| crate::port::required::JsError::error(error.to_string()))?;
        let parsed = import_specifiers_with(&source, language, masking)?;
        let mut unknown = |component: &str, reference: &str, line: f64, reason: &str| {
            unclassified.push(DetectorUnclassifiedReference {
                component: component.to_owned(),
                reference: reference.to_owned(),
                reason: reason.to_owned(),
                location: SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: None,
                    json_pointer: None,
                },
            });
        };
        for computed in &parsed.computed {
            unknown(
                "import",
                &computed.text,
                computed.line,
                "the specifier is computed at run time",
            );
        }
        for specifier in &parsed.literal {
            if specifier.registry == "jsr" {
                unknown(
                    "jsr",
                    &specifier.text,
                    specifier.line,
                    "Offing has no lifecycle data for JSR packages",
                );
                continue;
            }
            if rules.is_none() {
                rules = Some(load_rules()?);
            }
            let excerpt = lines
                .get((specifier.line.max(1.0) as usize) - 1)
                .map(|line| js_trim(line).to_owned())
                .unwrap_or_default();
            let loaded = rules.as_deref().unwrap_or(&[]);
            findings.extend(findings_for(specifier, loaded, &file, &excerpt)?);
        }
    }
    Ok(DetectorAnalysis {
        findings,
        unclassified,
    })
}

pub fn scan_scripts(root: &str, masking: &dyn MaskingBoundary) -> CoreResult<DetectorAnalysis> {
    scan_scripts_with_rules(root, masking, load_package_rules)
}
