//! Port of `src/image-scan/index.ts`.

use chrono::{SecondsFormat, Utc};
use indexmap::IndexMap;
use serde_json::{Map, Value};

use crate::port::check_dependency::{
    DependencyChecker, create_dependency_checker, system_tool_rules,
};
use crate::port::ebb_data::load_data_file;
use crate::port::offing_error::{PortError, PortResult};
use crate::port::reporters::shared::finding_order;
use crate::port::sbom_scan::active_data_info;
use crate::types::{
    Confidence, Finding, ImageComponent, ImageComponentKind, ImageComponentStatus, ScanCoverage,
    ScanResult, ScanResultImage, ScanResultSchemaVersion, SourceLocation,
};

use super::input::{ImageInput, read_image};
use super::inventory::{Observation, inventory};

fn from_js(error: crate::port::required::JsError) -> PortError {
    PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn rules_from(document: &Value) -> Vec<Value> {
    document
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// ```typescript
/// lifecycleChecker()
/// ```
pub fn lifecycle_checker() -> PortResult<DependencyChecker> {
    let runtimes = system_tool_rules()?;
    let container = load_data_file("registry/container.json").map_err(from_js)?;
    let npm = load_data_file("registry/npm.json").map_err(from_js)?;
    let mut rules = runtimes;
    rules.extend(rules_from(&container));
    rules.extend(rules_from(&npm));
    Ok(create_dependency_checker(&rules))
}

fn optional_text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// ```typescript
/// evaluate(component: Observation, check: ReturnType<typeof lifecycleChecker>): { status: ImageComponent["status"]; findings: Finding[] }
/// ```
pub fn evaluate(
    component: &Observation,
    check: &DependencyChecker,
) -> PortResult<(ImageComponentStatus, Vec<Finding>)> {
    let mut input = Map::new();
    input.insert("purl".into(), Value::String(component.purl.clone()));
    input.insert("version".into(), Value::String(component.version.clone()));
    input.insert(
        "kind".into(),
        serde_json::to_value(component.kind).unwrap_or(Value::Null),
    );
    input.insert(
        "location".into(),
        serde_json::to_value(&component.location).unwrap_or(Value::Null),
    );
    let checked = match check(&Value::Object(input)) {
        Ok(value) => value,
        Err(error) if error.name == "CheckDependencyError" => {
            return Ok((ImageComponentStatus::NoData, Vec::new()));
        }
        Err(error) => return Err(error),
    };
    let status = checked
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if status != "affected" {
        return Ok((
            if status == "not-affected" {
                ImageComponentStatus::NotAffected
            } else {
                ImageComponentStatus::NoData
            },
            Vec::new(),
        ));
    }
    let location = &component.location;
    let suffix = location.json_pointer.clone().unwrap_or_else(|| {
        location
            .line
            .map(crate::port::required::js_number)
            .unwrap_or_default()
    });
    let mut findings = Vec::new();
    let items = checked
        .get("findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for finding in &items {
        let rule_id = finding
            .get("ruleId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let severity =
            serde_json::from_value(finding.get("severity").cloned().unwrap_or(Value::Null))
                .map_err(|error| PortError::plain(error.to_string()))?;
        let sources = serde_json::from_value(
            finding
                .get("sources")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new())),
        )
        .map_err(|error| PortError::plain(error.to_string()))?;
        let migration = finding
            .get("migration")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| PortError::plain(error.to_string()))?;
        findings.push(Finding {
            id: format!("{rule_id}:{}#{suffix}", location.path),
            rule_id,
            detector: "image".into(),
            title: finding
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            summary: finding
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            severity,
            confidence: Confidence::Exact,
            location: location.clone(),
            dependency_path: None,
            replacement: optional_text(finding, "replacement"),
            requires: None,
            deadline: optional_text(finding, "deadline"),
            support: None,
            sources,
            advisory_ids: None,
            usages: None,
            impact: None,
            migration,
            effort: None,
            packages: None,
            affected_packages: None,
        });
    }
    Ok((ImageComponentStatus::Affected, findings))
}

fn location_key(location: &SourceLocation) -> String {
    format!(
        "{}:{}",
        location.path,
        location.line.map(|line| line as i64).unwrap_or(0)
    )
}

/// ```typescript
/// scanImage(input: ImageInput, root = process.cwd(), workspaceOnly = false): Promise<ScanResult>
/// ```
pub fn scan_image(
    input: &ImageInput,
    root: Option<&str>,
    workspace_only: bool,
) -> PortResult<ScanResult> {
    let root = root.map(str::to_owned).unwrap_or_else(|| {
        std::env::current_dir()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "/".into())
    });
    let archive = read_image(input, &root, workspace_only)?;
    let check = lifecycle_checker()?;
    let mut findings: IndexMap<String, Finding> = IndexMap::new();
    let mut components: Vec<ImageComponent> = Vec::new();
    for observation in inventory(&archive.config, &archive.files)? {
        let (status, evaluated) = evaluate(&observation, &check)?;
        for finding in evaluated {
            findings.insert(finding.id.clone(), finding);
        }
        components.push(ImageComponent {
            kind: observation.kind,
            purl: observation.purl,
            version: observation.version,
            location: observation.location,
            status,
        });
    }
    let mut sorted_findings: Vec<Finding> = findings.into_values().collect();
    sorted_findings.sort_by(|left, right| {
        let order = finding_order(left, right).unwrap_or(0.0);
        if order < 0.0 {
            std::cmp::Ordering::Less
        } else if order > 0.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let mut files_read: Vec<String> = components
        .iter()
        .map(|component| component.location.path.clone())
        .collect();
    files_read.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    files_read.dedup();
    let diagnostics = if components.is_empty() {
        vec!["No supported OS, runtime or package metadata was identified in the image.".into()]
    } else {
        Vec::new()
    };
    let _ = location_key;
    Ok(ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root,
        scanned_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        identity: None,
        image: Some(ScanResultImage {
            target: input.target.clone(),
            components: components.clone(),
        }),
        policy: None,
        findings: sorted_findings,
        jobs: None,
        unclassified: None,
        diagnostics,
        selection: None,
        data: Some(active_data_info()?),
        suppressions: None,
        as_of: None,
        coverage: Some(ScanCoverage {
            ecosystems: if components.is_empty() {
                Vec::new()
            } else {
                vec!["image".into()]
            },
            files_read,
            unsupported_files: Vec::new(),
            truncated: None,
        }),
        incompatibilities: None,
    })
}

/// Kept for callers that need the component kind name.
pub fn kind_name(kind: ImageComponentKind) -> &'static str {
    match kind {
        ImageComponentKind::Os => "os",
        ImageComponentKind::Runtime => "runtime",
        ImageComponentKind::Package => "package",
    }
}
