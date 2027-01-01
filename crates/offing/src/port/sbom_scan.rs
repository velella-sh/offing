//! Port of `src/sbom-scan.ts`.

use std::cmp::Ordering;
use std::io::Read;

use chrono::{SecondsFormat, Utc};
use indexmap::IndexMap;
use serde_json::{Map, Value};
use velella_ebb::types::domain::{DataInfo, EvidenceSource, Severity};

use crate::port::check_dependency::create_dependency_checker;
use crate::port::ebb_data::{bundled_rules, get_data_status};
use crate::port::offing_error::{PortError, PortResult, js_json_parse, node_fs_error};
use crate::port::paths::relative_posix;
use crate::port::reporters::shared::finding_order;
use crate::port::required::JsError;
use crate::port::sbom::input::{ScanInputOptions, scan_sbom_input};
use crate::types::{
    Confidence, Finding, ScanCoverage, ScanResult, ScanResultSchemaVersion, SourceLocation,
    UnclassifiedReference, UnclassifiedSummary,
};

pub const MAX_SBOM_BYTES: usize = 64 * 1024 * 1024;

fn from_js(error: JsError) -> PortError {
    PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

/// The active lifecycle data description, as `dataInfoFrom(await getActiveData())` returns it.
pub fn active_data_info() -> PortResult<DataInfo> {
    let status = get_data_status(None).map_err(from_js)?;
    let mut info = Map::new();
    for key in [
        "source",
        "version",
        "createdAt",
        "reviewedThrough",
        "ageDays",
        "stale",
    ] {
        info.insert(
            key.to_owned(),
            status.get(key).cloned().unwrap_or(Value::Null),
        );
    }
    serde_json::from_value(Value::Object(info))
        .map_err(|error| PortError::plain(format!("Invalid data info: {error}")))
}

fn text<'a>(value: &'a Value, key: &str) -> PortResult<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| PortError::plain(format!("missing {key}")))
}

fn parse_severity(value: Option<&Value>) -> PortResult<Severity> {
    serde_json::from_value(value.cloned().unwrap_or(Value::Null))
        .map_err(|error| PortError::plain(error.to_string()))
}

fn parse_sources(value: Option<&Value>) -> PortResult<Vec<EvidenceSource>> {
    serde_json::from_value(value.cloned().unwrap_or_else(|| Value::Array(Vec::new())))
        .map_err(|error| PortError::plain(error.to_string()))
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn optional_guidance(value: &Value, key: &str) -> Option<serde_json::Value> {
    value.get(key).cloned()
}

/// ```typescript
/// findingsFor(path: string, component: SbomComponentCheck): Finding[]
/// ```
pub fn findings_for(path: &str, component: &Value) -> PortResult<Vec<Finding>> {
    if component.get("status").and_then(Value::as_str) != Some("affected") {
        return Ok(Vec::new());
    }
    let location = component
        .get("location")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let json_pointer = location
        .split_once("/externalRefs/")
        .map(|(head, _)| head)
        .unwrap_or(location);
    let findings = component
        .get("findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut output = Vec::new();
    for finding in &findings {
        let rule_id = text(finding, "ruleId")?.to_owned();
        let title = text(finding, "title")?.to_owned();
        let summary = text(finding, "summary")?.to_owned();
        let severity = parse_severity(finding.get("severity"))?;
        let sources = parse_sources(finding.get("sources"))?;
        let deadline = optional_string(finding, "deadline");
        let replacement = optional_string(finding, "replacement");
        let migration = optional_guidance(finding, "migration")
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| PortError::plain(error.to_string()))?;
        output.push(Finding {
            id: format!("{rule_id}:{path}#{json_pointer}"),
            rule_id,
            detector: "sbom".into(),
            title,
            summary,
            severity,
            confidence: Confidence::Exact,
            location: SourceLocation {
                path: path.to_owned(),
                line: None,
                column: None,
                json_pointer: Some(json_pointer.to_owned()),
            },
            dependency_path: None,
            replacement,
            requires: None,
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
        });
    }
    Ok(output)
}

/// ```typescript
/// scanSbom(input: unknown, root: string, path: string): Promise<ScanResult>
/// ```
pub fn scan_sbom(input: &Value, root: &str, path: &str) -> PortResult<ScanResult> {
    let rules = bundled_rules().map_err(from_js)?;
    let checker = create_dependency_checker(&rules);
    let mut unclassified: Vec<UnclassifiedReference> = Vec::new();
    let results = {
        let check = |input: &Value| checker(input);
        let mut options = ScanInputOptions {
            check: Some(&check),
            on_missing_purl: Some(&mut |component, json_pointer| {
                unclassified.push(UnclassifiedReference {
                    detector: "sbom".into(),
                    component: component.to_owned(),
                    reference: json_pointer.to_owned(),
                    reason: "Missing PURL".into(),
                    location: SourceLocation {
                        path: path.to_owned(),
                        line: None,
                        column: None,
                        json_pointer: Some(json_pointer.to_owned()),
                    },
                });
            }),
            on_component: None,
        };
        scan_sbom_input(input, &mut options)?
    };
    let mut deduped: IndexMap<String, Finding> = IndexMap::new();
    for component in &results {
        for finding in findings_for(path, component)? {
            deduped.insert(finding.id.clone(), finding);
        }
    }
    let mut findings: Vec<Finding> = deduped.into_values().collect();
    findings.sort_by(|left, right| {
        let order = finding_order(left, right).unwrap_or(0.0);
        if order < 0.0 {
            Ordering::Less
        } else if order > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
    let diagnostics = unclassified
        .iter()
        .map(|entry| {
            let serialized =
                serde_json::to_string(&entry.component).unwrap_or_else(|_| "\"\"".to_owned());
            format!(
                "Skipped {} at {}: missing PURL.",
                serialized, entry.reference
            )
        })
        .collect::<Vec<_>>();
    let summary = if unclassified.is_empty() {
        None
    } else {
        Some(UnclassifiedSummary {
            count: unclassified.len() as f64,
            references: unclassified,
        })
    };
    Ok(ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: root.to_owned(),
        scanned_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        identity: None,
        image: None,
        policy: None,
        findings,
        jobs: None,
        unclassified: summary,
        diagnostics,
        selection: None,
        data: Some(active_data_info()?),
        suppressions: None,
        as_of: None,
        coverage: Some(ScanCoverage {
            ecosystems: Vec::new(),
            files_read: vec![path.to_owned()],
            unsupported_files: Vec::new(),
            truncated: None,
        }),
        incompatibilities: None,
    })
}

fn decode_input(bytes: &[u8]) -> PortResult<Value> {
    let lost = String::from_utf8_lossy(bytes);
    let text = lost.strip_prefix('\u{FEFF}').unwrap_or(&lost);
    js_json_parse(text)
}

/// ```typescript
/// readInput(stream: AsyncIterable<Buffer>): Promise<unknown>
/// ```
pub fn read_input_bytes(bytes: &[u8]) -> PortResult<Value> {
    if bytes.len() > MAX_SBOM_BYTES {
        return Err(PortError::plain("SBOM exceeds the 64 MiB input limit."));
    }
    decode_input(bytes)
}

fn read_input_reader(reader: &mut impl Read) -> PortResult<Vec<u8>> {
    let mut chunks: Vec<u8> = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| PortError::plain(error.to_string()))?;
        if read == 0 {
            break;
        }
        if chunks.len() + read > MAX_SBOM_BYTES {
            return Err(PortError::plain("SBOM exceeds the 64 MiB input limit."));
        }
        chunks.extend_from_slice(&buffer[..read]);
    }
    Ok(chunks)
}

/// ```typescript
/// outsideRoot(relative: string): boolean
/// ```
pub fn outside_root(relative: &str) -> bool {
    relative == ".."
        || relative.starts_with("../")
        || relative.starts_with('/')
        || relative.starts_with('\\')
        || (relative.len() >= 3
            && relative.as_bytes()[0].is_ascii_alphabetic()
            && relative.as_bytes()[1] == b':'
            && matches!(relative.as_bytes()[2], b'/' | b'\\'))
}

fn realpath(path: &str) -> PortResult<String> {
    std::fs::canonicalize(path)
        .map(|value| value.to_string_lossy().into_owned())
        .map_err(|error| PortError::plain(node_fs_error(&error, "realpath", path).message))
}

fn is_regular_file(path: &str) -> PortResult<bool> {
    match std::fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) => Err(PortError::plain(
            node_fs_error(&error, "stat", path).message,
        )),
    }
}

fn current_directory() -> String {
    std::env::current_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "/".into())
}

/// ```typescript
/// readSbomDocument(file: string, root = process.cwd(), workspaceOnly = false): Promise<unknown>
/// ```
pub fn read_sbom_document(
    file: &str,
    root: Option<&str>,
    workspace_only: bool,
) -> PortResult<Value> {
    let root = root.map(str::to_owned).unwrap_or_else(current_directory);
    let absolute = crate::port::offing_error::js_resolve(&[&root, file]);
    let result = (|| -> PortResult<Value> {
        if file == "-" && workspace_only {
            return Err(PortError::plain("The Action requires a workspace file."));
        }
        if workspace_only {
            let root_real = realpath(&root)?;
            let file_real = realpath(&absolute)?;
            let relative = relative_posix(&root_real, &file_real).map_err(from_js)?;
            if outside_root(&relative) {
                return Err(PortError::plain("The SBOM must be inside the scan root."));
            }
        }
        if file != "-" && !is_regular_file(&absolute)? {
            return Err(PortError::plain("Expected a regular SBOM file."));
        }
        let bytes = if file == "-" {
            let stdin = std::io::stdin();
            let mut handle = stdin.lock();
            read_input_reader(&mut handle)?
        } else {
            let file_handle = std::fs::File::open(&absolute).map_err(|error| {
                PortError::plain(node_fs_error(&error, "open", &absolute).message)
            })?;
            let mut reader = file_handle;
            read_input_reader(&mut reader)?
        };
        if bytes.len() > MAX_SBOM_BYTES {
            return Err(PortError::plain("SBOM exceeds the 64 MiB input limit."));
        }
        decode_input(&bytes)
    })();
    match result {
        Ok(value) => Ok(value),
        Err(error) => Err(PortError::offing(
            "invalid-sbom",
            format!("Cannot read SBOM {file}: {}", error.message),
        )),
    }
}

/// ```typescript
/// scanSbomFile(file: string, root = process.cwd(), workspaceOnly = false): Promise<ScanResult>
/// ```
pub fn scan_sbom_file(
    file: &str,
    root: Option<&str>,
    workspace_only: bool,
) -> PortResult<ScanResult> {
    let root = root.map(str::to_owned).unwrap_or_else(current_directory);
    let input = read_sbom_document(file, Some(&root), workspace_only)?;
    let absolute = crate::port::offing_error::js_resolve(&[&root, file]);
    let relative = relative_posix(&root, &absolute).map_err(from_js)?;
    if file == "-" {
        return scan_sbom(&input, &root, "stdin.sbom.json");
    }
    if outside_root(&relative) {
        let path = std::path::Path::new(&absolute);
        let directory = path
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned())
            .filter(|parent| !parent.is_empty())
            .unwrap_or_else(|| "/".into());
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        return scan_sbom(&input, &directory, &name);
    }
    scan_sbom(&input, &root, &relative)
}
