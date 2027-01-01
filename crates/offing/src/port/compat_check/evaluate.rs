//! Port of `src/compat-check/evaluate.ts`.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::infra_compat::gpu::evaluate_gpu;
use crate::port::infra_compat::kubernetes::evaluate_kubernetes;
use crate::port::offing_error::{PortError, PortResult};
use crate::port::required::js_number;
use crate::types::{Incompatibility, IncompatibilityDomain, SourceLocation};

use super::support::{
    Repository, VersionFact, incompatibility, nearest, open_repository, versions_of,
};

static FRAMEWORK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^pkg:(?:pypi/(?:torch|tensorflow(?:-gpu)?)|generic/nvidia/.*)$")
        .expect("framework regex")
});

fn ebb_error(error: velella_ebb::errors::EbbError) -> PortError {
    PortError::named("EbbError", error.code.as_str(), error.message)
}

/// ```typescript
/// domainOf(purl: string): IncompatibilityDomain
/// ```
pub fn domain_of(purl: &str) -> IncompatibilityDomain {
    if purl.starts_with("pkg:npm/") {
        return IncompatibilityDomain::Javascript;
    }
    if purl.starts_with("pkg:pypi/") {
        return IncompatibilityDomain::Python;
    }
    if purl.starts_with("pkg:bioconductor/") || purl == "pkg:generic/bioconductor" {
        return IncompatibilityDomain::Bioconductor;
    }
    if purl.ends_with("/postgresql") || purl.ends_with("/mysql-connector-j") {
        return IncompatibilityDomain::DatabaseDriver;
    }
    IncompatibilityDomain::BuildTool
}

/// ```typescript
/// rejection(subject: VersionFact, runtime: VersionFact)
/// ```
pub fn rejection(subject: &VersionFact, runtime: &VersionFact) -> PortResult<Option<Value>> {
    let mut row: Option<Value> = None;
    for version in versions_of(subject) {
        for runtime_version in versions_of(runtime) {
            let result = velella_ebb::compat::supports(
                &subject.purl,
                &version,
                &runtime.purl,
                &runtime_version,
                None,
            )
            .map_err(ebb_error)?;
            if result.get("status").and_then(Value::as_str) != Some("not-supported") {
                return Ok(None);
            }
            row = result.get("row").cloned();
        }
    }
    Ok(row)
}

/// ```typescript
/// evaluateFacts(facts: readonly VersionFact[]): Incompatibility[]
/// ```
pub fn evaluate_facts(facts: &[VersionFact]) -> PortResult<Vec<Incompatibility>> {
    let mut by_purl: IndexMap<String, Vec<VersionFact>> = IndexMap::new();
    for entry in facts {
        by_purl
            .entry(entry.purl.clone())
            .or_default()
            .push(entry.clone());
    }
    let mut found = Vec::new();
    for subject in facts {
        if FRAMEWORK.is_match(&subject.purl) {
            continue;
        }
        for (purl, candidates) in &by_purl {
            if purl == &subject.purl {
                continue;
            }
            for runtime in nearest(subject, candidates) {
                let row = rejection(subject, &runtime)?;
                let Some(row) = row else {
                    continue;
                };
                let vers = row
                    .get("requires")
                    .and_then(Value::as_array)
                    .and_then(|requirements| {
                        requirements.iter().find(|requirement| {
                            requirement.get("purl").and_then(Value::as_str) == Some(purl.as_str())
                        })
                    })
                    .and_then(|requirement| requirement.get("vers").and_then(Value::as_str));
                let Some(vers) = vers else {
                    continue;
                };
                let source = row.get("source").cloned().unwrap_or(Value::Null);
                found.push(incompatibility(
                    domain_of(&subject.purl),
                    subject,
                    &runtime,
                    vers,
                    &source,
                ));
            }
        }
    }
    Ok(found)
}

fn location_text(location: &SourceLocation, purl: &str) -> String {
    let line = location
        .line
        .map(js_number)
        .unwrap_or_else(|| "undefined".into());
    format!("{}:{line}:{purl}", location.path)
}

/// ```typescript
/// key({ domain, subject, requires }: Incompatibility): string
/// ```
pub fn key(entry: &Incompatibility) -> String {
    let domain = serde_json::to_value(entry.domain)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default();
    format!(
        "{domain} {} {}",
        location_text(&entry.subject.location, &entry.subject.purl),
        location_text(&entry.requires.location, &entry.requires.purl)
    )
}

fn sort_and_dedupe(found: Vec<Incompatibility>) -> Vec<Incompatibility> {
    let mut unique: IndexMap<String, Incompatibility> = IndexMap::new();
    for entry in found {
        unique.insert(key(&entry), entry);
    }
    let mut entries: Vec<Incompatibility> = unique.into_values().collect();
    entries.sort_by(|left, right| locale_compare(&key(left), &key(right)));
    entries
}

/// Evaluates every incompatibility from facts already collected by the deferred facts seam.
pub fn find_incompatibilities_with_facts(
    root: &str,
    ignored: Option<&dyn Fn(&str) -> bool>,
    facts: &[VersionFact],
) -> PortResult<Vec<Incompatibility>> {
    let repository = open_repository(root, ignored)?;
    let mut found = evaluate_facts(facts)?;
    found.extend(evaluate_kubernetes(&repository)?);
    found.extend(evaluate_gpu(&repository, facts)?);
    Ok(sort_and_dedupe(found))
}

/// Evaluates incompatibilities by asking the injected facts seam for the repository's facts.
pub fn find_incompatibilities_injected(
    root: &str,
    ignored: Option<&dyn Fn(&str) -> bool>,
    collect: &dyn Fn(&Repository) -> PortResult<Vec<VersionFact>>,
) -> PortResult<Vec<Incompatibility>> {
    let repository = open_repository(root, ignored)?;
    let facts = collect(&repository)?;
    let mut found = evaluate_facts(&facts)?;
    found.extend(evaluate_kubernetes(&repository)?);
    found.extend(evaluate_gpu(&repository, &facts)?);
    Ok(sort_and_dedupe(found))
}

/// ```typescript
/// findIncompatibilities(root: string, ignored = () => false): Promise<Incompatibility[]>
/// ```
///
/// The `src/compat-check/facts.ts` collector is deferred to the Drift package; use
/// [`find_incompatibilities_with_facts`] or [`find_incompatibilities_injected`] until it lands.
pub fn find_incompatibilities(
    _root: &str,
    _ignored: Option<&Value>,
) -> PortResult<Vec<Incompatibility>> {
    Err(PortError::plain(
        "deferred: src/compat-check/facts.ts collectVersionFacts is not wired yet",
    ))
}
