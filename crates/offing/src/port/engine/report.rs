//! Port of `src/engine/report.ts`.

use std::collections::BTreeSet;

use crate::port::collation::locale_compare;
use crate::port::engine::detect::EngineDetector;
use crate::port::engine::discover::{COVERAGE_WALK_LIMIT, build_scan_coverage};
use crate::port::required::CoreResult;
use crate::types::{
    DataInfo, Finding, MultiScanResult, ScanCoverage, ScanFileSystem, ScanResult,
    ScanResultSchemaVersion, UnclassifiedReference, UnclassifiedSummary,
};

/// The resolved parts of a scan that the final result is assembled from.
pub struct ScanReport<'a> {
    pub root: &'a str,
    pub scanned_at: &'a str,
    pub detectors: &'a [&'a dyn EngineDetector],
    pub findings: &'a [Finding],
    pub references: &'a [UnclassifiedReference],
    pub repo_files: &'a [String],
    pub file_system: &'a dyn ScanFileSystem,
    pub diagnostics: &'a [String],
    pub data: Option<DataInfo>,
}

/// Scans that covered several paths show one line per project, then a total.
pub fn render_multi_scan_text(scan: &MultiScanResult) -> String {
    let mut lines: Vec<String> = scan
        .projects
        .iter()
        .map(|project| {
            let noun = if project.findings == 1.0 {
                "finding"
            } else {
                "findings"
            };
            format!(
                "{}: {} {noun}",
                project.path,
                crate::port::required::js_number(project.findings)
            )
        })
        .collect();
    let findings_noun = if scan.total.findings == 1.0 {
        "finding"
    } else {
        "findings"
    };
    let projects_noun = if scan.total.projects == 1.0 {
        "project"
    } else {
        "projects"
    };
    lines.push(String::new());
    lines.push(format!(
        "Total: {} {findings_noun} across {} {projects_noun}",
        crate::port::required::js_number(scan.total.findings),
        crate::port::required::js_number(scan.total.projects)
    ));
    lines.join("\n")
}

/// Assembles the stable `offing.scan.v1` result, including the coverage it can prove.
pub fn build_scan_result(report: &ScanReport<'_>) -> CoreResult<ScanResult> {
    let coverage = coverage_of(report)?;
    Ok(ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: report.root.to_owned(),
        scanned_at: report.scanned_at.to_owned(),
        identity: None,
        image: None,
        policy: None,
        findings: report.findings.to_vec(),
        jobs: None,
        unclassified: Some(UnclassifiedSummary {
            count: report.references.len() as f64,
            references: report.references.to_vec(),
        }),
        diagnostics: report.diagnostics.to_vec(),
        selection: None,
        data: report.data.clone(),
        suppressions: None,
        as_of: None,
        coverage,
        incompatibilities: None,
    })
}

pub fn coverage_of(report: &ScanReport<'_>) -> CoreResult<Option<ScanCoverage>> {
    if report.detectors.is_empty() {
        return Ok(None);
    }
    if !report.findings.is_empty() {
        let mut ecosystems: Vec<String> = report
            .findings
            .iter()
            .map(|finding| finding.detector.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        ecosystems.sort_by(|left, right| locale_compare(left, right));
        let mut files_read = report.repo_files.to_vec();
        files_read.sort_by(|left, right| locale_compare(left, right));
        let mut unsupported: Vec<String> = report
            .references
            .iter()
            .map(|reference| reference.location.path.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        unsupported.sort_by(|left, right| locale_compare(left, right));
        return Ok(Some(ScanCoverage {
            ecosystems,
            files_read,
            unsupported_files: unsupported,
            truncated: None,
        }));
    }
    let paths: Vec<String> = report
        .references
        .iter()
        .map(|reference| reference.location.path.clone())
        .collect();
    Ok(Some(build_scan_coverage(
        report.root,
        report.detectors,
        &paths,
        Some(COVERAGE_WALK_LIMIT),
        Some(report.file_system),
    )?))
}
