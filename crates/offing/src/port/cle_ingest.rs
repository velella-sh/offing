//! Port of `src/cle-ingest.ts`.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use velella_ebb::check_core::CheckOptions;
use velella_ebb::cle::index::read_cle;
use velella_ebb::errors::EbbError;
use velella_ebb::lifecycle_docs::{LifecycleError, ReadOptions, client};
use velella_ebb::openeox::index::read_open_eox;
use velella_ebb::purl::purl_identity;

use crate::port::collation::locale_compare;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::offing_error::{js_join, js_json_parse, js_resolve, js_trim, node_fs_error};
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::sdk::DETECTOR_API_VERSION;
use crate::types::{
    DetectorContext, DetectorFinding, DetectorInputs, EvidenceSource, ScanFileSystem, Severity,
    SourceLocation,
};

/// File name Offing looks for at the root of an installed package.
pub const CLE_FILE_NAME: &str = "cle.json";
pub const OPENEOX_FILE_NAME: &str = "openeox.json";
pub const DEFAULT_SCANNED_AT: &str = "9999-12-31T23:59:59.999Z";

const LOCAL_DOCUMENT_SOURCE: &str = "https://velella.sh/offing/";
const REPORTABLE: [&str; 4] = [
    "endOfSupport",
    "endOfLife",
    "endOfDevelopment",
    "endOfDistribution",
];
const SKIPPED_NODE_MODULES: [&str; 2] = [".bin", ".cache"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleEventRecord {
    pub id: f64,
    #[serde(rename = "type")]
    pub event_type: String,
    pub effective: String,
    pub description: String,
    pub references: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleIngestOptions {
    /// ISO-8601 scan time used to decide scheduled vs reached severity. Callers pass the scan timestamp;
    /// this module never reads the clock.
    pub scanned_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortedEntry {
    pub name: String,
    pub is_directory: bool,
    pub is_symbolic_link: bool,
}

fn reportable_text(value: &str) -> bool {
    REPORTABLE.contains(&value)
}

pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

pub fn is_non_empty_string(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !js_trim(text).is_empty())
}

pub fn deadline_of(effective: &str) -> Option<String> {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = PATTERN
        .get_or_init(|| Regex::new(r"^([0-9]{4}-[0-9]{2}-[0-9]{2})").expect("deadline regex"));
    pattern
        .captures(effective)
        .and_then(|captures| captures.get(1).map(|group| group.as_str().to_owned()))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn local_timestamp(value: chrono::NaiveDateTime) -> Option<i64> {
    use chrono::{Local, LocalResult, TimeZone};
    let offset = match Local.from_local_datetime(&value) {
        LocalResult::Single(value) => return Some(value.timestamp_millis()),
        LocalResult::Ambiguous(earliest, _) => return Some(earliest.timestamp_millis()),
        LocalResult::None => {
            // Date.parse resolves a skipped spring-forward local time with the offset before the transition.
            let previous = value.checked_sub_signed(chrono::TimeDelta::hours(24))?;
            match Local.from_local_datetime(&previous) {
                LocalResult::Single(previous) | LocalResult::Ambiguous(previous, _) => {
                    *previous.offset()
                }
                LocalResult::None => Local.offset_from_utc_datetime(&previous),
            }
        }
    };
    Some(
        value
            .checked_sub_offset(offset)?
            .and_utc()
            .timestamp_millis(),
    )
}

fn parse_offset_timestamp(normalized: &str) -> Option<i64> {
    let with_offset = if let Some(prefix) = normalized
        .strip_suffix('Z')
        .or_else(|| normalized.strip_suffix('z'))
    {
        format!("{prefix}+00:00")
    } else {
        normalized.to_owned()
    };
    const FORMATS: [&str; 4] = [
        "%Y-%m-%dT%H:%M:%S%.f%z",
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M%z",
        "%Y-%m-%dT%H:%M%:z",
    ];
    FORMATS.iter().find_map(|format| {
        chrono::DateTime::parse_from_str(&with_offset, format)
            .ok()
            .map(|value| value.timestamp_millis())
    })
}

fn parse_js_date(text: &str) -> Option<i64> {
    let text = js_trim(text);
    if text.is_empty() {
        return None;
    }
    if let Ok(value) = chrono::DateTime::parse_from_rfc3339(text) {
        return Some(value.timestamp_millis());
    }
    let normalized = if text.len() > 10 && text.as_bytes().get(10) == Some(&b' ') {
        format!("{}T{}", &text[..10], &text[11..])
    } else {
        text.to_owned()
    };
    if normalized != text
        && let Ok(value) = chrono::DateTime::parse_from_rfc3339(&normalized)
    {
        return Some(value.timestamp_millis());
    }
    if let Some(timestamp) = parse_offset_timestamp(&normalized) {
        return Some(timestamp);
    }
    if let Ok(value) = chrono::NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%dT%H:%M:%S%.f") {
        return local_timestamp(value);
    }
    if let Ok(value) = chrono::NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%dT%H:%M") {
        return local_timestamp(value);
    }
    if let Ok(value) = chrono::DateTime::parse_from_rfc2822(text) {
        return Some(value.timestamp_millis());
    }
    if text.len() == 10 {
        if let Ok(date) = chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d") {
            return Some(date.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis());
        }
        return None;
    }
    if text.len() == 7 {
        let year: i32 = text.get(..4)?.parse().ok()?;
        let month: u32 = text.get(5..7)?.parse().ok()?;
        if text.as_bytes().get(4) != Some(&b'-') || !(1..=12).contains(&month) {
            return None;
        }
        let date = chrono::NaiveDate::from_ymd_opt(year, month, 1)?;
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis());
    }
    if text.len() == 4
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && days_in_month(text.parse().ok()?, 1) > 0
    {
        let year: i32 = text.parse().ok()?;
        let date = chrono::NaiveDate::from_ymd_opt(year, 1, 1)?;
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis());
    }
    None
}

/// True when the event's effective time is still in the future relative to the scan timestamp.
pub fn is_scheduled(effective: &str, scanned_at: &str) -> bool {
    let (Some(effective_ms), Some(scanned_ms)) =
        (parse_js_date(effective), parse_js_date(scanned_at))
    else {
        return false;
    };
    effective_ms > scanned_ms
}

pub fn package_purl(name: &str) -> Option<String> {
    if name.is_empty() || name.starts_with('.') || name.contains('\\') || name.contains("..") {
        return None;
    }
    let purl = if name.starts_with('@') {
        let units: Vec<u16> = name.encode_utf16().collect();
        let slash = units.iter().position(|unit| *unit == b'/' as u16)?;
        if slash <= 1 || slash == units.len() - 1 {
            return None;
        }
        let scope = String::from_utf16(&units[1..slash]).ok()?;
        let package = String::from_utf16(&units[slash + 1..]).ok()?;
        format!("pkg:npm/{scope}/{package}")
    } else {
        format!("pkg:npm/{name}")
    };
    purl_identity(&purl).ok()
}

fn is_http_url(reference: &str) -> bool {
    reference
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
        || reference
            .get(..8)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"))
}

fn percent_encode_path(path: &str) -> String {
    let mut output = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'!' | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b'-'
                    | b'.'
                    | b'/'
                    | b':'
                    | b';'
                    | b'='
                    | b'@'
                    | b'_'
            )
        {
            output.push(char::from(byte));
        } else {
            let _ = write!(&mut output, "%{byte:02X}");
        }
    }
    output
}

/// `pathToFileURL(path).href` for native POSIX and Windows paths.
pub fn path_to_file_url(path: &str) -> String {
    let absolute = js_resolve(&[path]);
    if cfg!(windows) {
        let normalized = absolute.replace('\\', "/");
        if normalized.starts_with("//") {
            return format!("file:{}", percent_encode_path(&normalized));
        }
        if !normalized.starts_with('/') {
            return format!("file:///{}", percent_encode_path(&normalized));
        }
        return format!("file://{}", percent_encode_path(&normalized));
    }
    format!("file://{}", percent_encode_path(&absolute))
}

fn evidence_source(title: &str, url: String) -> EvidenceSource {
    EvidenceSource {
        title: title.to_owned(),
        url,
        accessed_at: None,
        archive_url: None,
        archived_at: None,
        pointer: None,
    }
}

pub fn sources_for(cle_path: &str, event: &CleEventRecord) -> Vec<EvidenceSource> {
    let mut sources = vec![evidence_source(
        "Maintainer CLE declaration",
        path_to_file_url(cle_path),
    )];
    for reference in &event.references {
        if is_http_url(reference) {
            sources.push(evidence_source("CLE event reference", reference.clone()));
        }
    }
    sources
}

pub fn rule_id_for(package_identity: &str, event: &CleEventRecord) -> String {
    let stripped = package_identity
        .strip_prefix("pkg:")
        .unwrap_or(package_identity);
    let mut slug = String::new();
    let mut pending_dash = false;
    for character in stripped.chars() {
        if character.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(character);
        } else {
            pending_dash = true;
        }
    }
    format!("cle.{}.{}.{}", event.event_type, slug, js_number(event.id))
}

fn title_for(event_type: &str) -> &'static str {
    match event_type {
        "endOfLife" => "End of life",
        "endOfDistribution" => "End of distribution",
        "endOfSupport" => "End of support",
        "endOfDevelopment" => "End of development",
        _ => "",
    }
}

fn reached_severity(event_type: &str) -> Severity {
    match event_type {
        "endOfLife" | "endOfDistribution" => Severity::High,
        _ => Severity::Medium,
    }
}

pub fn finding_for(
    root: &str,
    cle_path: &str,
    package_identity: &str,
    version: &str,
    event: &CleEventRecord,
    scanned_at: &str,
) -> CoreResult<DetectorFinding> {
    let path = relative_posix(root, cle_path)?;
    let deadline = deadline_of(&event.effective);
    let scheduled = is_scheduled(&event.effective, scanned_at);
    let base_title = title_for(&event.event_type);
    let title = if scheduled {
        format!("{base_title} scheduled (maintainer CLE)")
    } else {
        format!("{base_title} (maintainer CLE)")
    };
    let trimmed = js_trim(&event.description);
    let detail = if trimmed.is_empty() {
        format!(
            "{package_identity}@{version} matches a maintainer-declared {} event.",
            event.event_type
        )
    } else {
        trimmed.to_owned()
    };
    let when = match (&deadline, scheduled) {
        (Some(deadline), true) => format!(" Scheduled for {deadline}."),
        (Some(deadline), false) => format!(" Effective {deadline}."),
        (None, _) => String::new(),
    };
    let rule_id = rule_id_for(package_identity, event);
    let id = format!("{rule_id}:{path}:1");
    let severity = if scheduled {
        Severity::Low
    } else {
        reached_severity(&event.event_type)
    };
    Ok(DetectorFinding {
        id,
        rule_id,
        title,
        summary: format!("{detail}{when}"),
        severity,
        confidence: None,
        location: SourceLocation {
            path,
            line: Some(1.0),
            column: None,
            json_pointer: None,
        },
        dependency_path: None,
        replacement: None,
        requires: None,
        deadline,
        support: None,
        sources: sources_for(cle_path, event),
        advisory_ids: None,
        usages: None,
        impact: None,
        migration: None,
        effort: None,
        packages: None,
        affected_packages: None,
    })
}

fn io_error(error: std::io::Error, action: &str, path: &str) -> JsError {
    let port = node_fs_error(&error, action, path);
    JsError {
        name: port.name,
        message: port.message,
        code: port.code,
    }
}

pub fn read_json(path: &str) -> CoreResult<Option<Value>> {
    let filesystem = NodeFileSystem;
    let text = match filesystem.read_text(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            let action = if error.kind() == std::io::ErrorKind::IsADirectory {
                "read"
            } else {
                "open"
            };
            return Err(io_error(error, action, path));
        }
    };
    match js_json_parse(&text) {
        Ok(value) => Ok(Some(value)),
        Err(_) => Ok(None),
    }
}

pub fn read_sorted_entries(directory: &str) -> Vec<SortedEntry> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let file_type = entry.file_type().ok();
        result.push(SortedEntry {
            name,
            is_directory: file_type.as_ref().is_some_and(|kind| kind.is_dir()),
            is_symbolic_link: file_type.as_ref().is_some_and(|kind| kind.is_symlink()),
        });
    }
    result.sort_by(|left, right| locale_compare(&left.name, &right.name));
    result
}

pub fn consider_package(directory: &str, found: &mut Vec<String>) {
    found.push(directory.to_owned());
    walk_node_modules(&js_join(&[directory, "node_modules"]), found);
}

pub fn walk_node_modules(directory: &str, found: &mut Vec<String>) {
    for entry in read_sorted_entries(directory) {
        if entry.is_symbolic_link
            || SKIPPED_NODE_MODULES.contains(&entry.name.as_str())
            || !entry.is_directory
        {
            continue;
        }
        let path = js_join(&[directory, &entry.name]);
        if entry.name == ".pnpm" {
            for store in read_sorted_entries(&path) {
                if store.is_symbolic_link || !store.is_directory {
                    continue;
                }
                walk_node_modules(&js_join(&[&path, &store.name, "node_modules"]), found);
            }
        } else if entry.name.starts_with('@') {
            for child in read_sorted_entries(&path) {
                if child.is_symbolic_link || !child.is_directory {
                    continue;
                }
                consider_package(&js_join(&[&path, &child.name]), found);
            }
        } else {
            consider_package(&path, found);
        }
    }
}

/// Installed packages whose `node_modules` tree should be checked for CLE/OpenEoX documents.
pub fn cle_packages(root: &str) -> Vec<String> {
    let mut found = Vec::new();
    walk_node_modules(&js_join(&[root, "node_modules"]), &mut found);
    found.sort_by(|left, right| locale_compare(left, right));
    found
}

pub fn reportable_type(value: &Value) -> bool {
    value.as_str().is_some_and(reportable_text)
}

pub fn event_id(event: &Value) -> f64 {
    event.get("id").and_then(Value::as_f64).unwrap_or(0.0)
}

fn ebb_error(error: EbbError) -> JsError {
    let code = error.code.as_str();
    let name = match code {
        "invalid-version" => "VersError",
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(code)
}

fn lifecycle_error(error: LifecycleError) -> JsError {
    if !error.issues.is_empty() {
        JsError::new("LifecycleDocumentError", error.error.message)
            .with_code(error.error.code.as_str())
    } else {
        ebb_error(error.error)
    }
}

pub fn matching_cle_events(
    document: &Value,
    purl: &str,
    version: &str,
    as_of: &str,
) -> CoreResult<Vec<CleEventRecord>> {
    let Some(object) = document.as_object() else {
        return Ok(Vec::new());
    };
    let Some(source_events) = object.get("events").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    if !source_events.iter().all(is_record) {
        return Ok(Vec::new());
    }
    let mut events: Vec<Value> = source_events
        .iter()
        .filter(|event| {
            let Some(fields) = event.as_object() else {
                return false;
            };
            let event_type = fields.get("type").and_then(Value::as_str);
            event_type == Some("withdrawn")
                || (event_type.is_some_and(reportable_text) && fields.contains_key("versions"))
        })
        .cloned()
        .collect();
    events.sort_by(|left, right| event_id(right).total_cmp(&event_id(left)));
    if events.is_empty() {
        return Ok(Vec::new());
    }
    let mut matching = Map::new();
    for key in ["$schema", "identifier", "updatedAt"] {
        if let Some(value) = object.get(key) {
            matching.insert(key.to_owned(), value.clone());
        }
    }
    let mapped: Vec<Value> = events
        .iter()
        .map(|event| {
            let fields = event.as_object().expect("record");
            let event_type = fields.get("type").and_then(Value::as_str).unwrap_or("");
            let mut target = Map::new();
            if event_type == "withdrawn" {
                for key in ["id", "type", "effective", "published", "eventId"] {
                    if let Some(value) = fields.get(key) {
                        target.insert(key.to_owned(), value.clone());
                    }
                }
            } else {
                if let Some(value) = fields.get("id") {
                    target.insert("id".to_owned(), value.clone());
                }
                target.insert("type".to_owned(), Value::String("endOfLife".to_owned()));
                for key in ["effective", "published", "versions"] {
                    if let Some(value) = fields.get(key) {
                        target.insert(key.to_owned(), value.clone());
                    }
                }
            }
            Value::Object(target)
        })
        .collect();
    matching.insert("events".to_owned(), Value::Array(mapped));
    let matching_document = Value::Object(matching);
    let read = match read_cle(
        &matching_document,
        &ReadOptions {
            source: LOCAL_DOCUMENT_SOURCE,
            as_of: Some(as_of),
        },
    ) {
        Ok(value) => value,
        Err(error) if !error.issues.is_empty() => return Ok(Vec::new()),
        Err(error) => return Err(ebb_error(error.error)),
    };
    let client = client(&read).map_err(ebb_error)?;
    let checked = client
        .check(purl, Some(version), &CheckOptions::default())
        .map_err(ebb_error)?;
    let mut pointers: HashSet<String> = HashSet::new();
    if let Some(matches) = checked.get("matches").and_then(Value::as_array) {
        for item in matches {
            if let Some(sources) = item.get("sources").and_then(Value::as_array) {
                for source in sources {
                    if let Some(pointer) = source.get("pointer").and_then(Value::as_str) {
                        pointers.insert(pointer.to_owned());
                    }
                }
            }
        }
    }
    let mut result = Vec::new();
    for (index, event) in events.iter().enumerate() {
        if !pointers.contains(&format!("/events/{index}/effective")) {
            continue;
        }
        let fields = event.as_object().expect("record");
        let Some(id) = fields.get("id").and_then(Value::as_f64) else {
            continue;
        };
        let Some(effective) = fields.get("effective").and_then(Value::as_str) else {
            continue;
        };
        let Some(event_type) = fields.get("type").and_then(Value::as_str) else {
            continue;
        };
        if !reportable_text(event_type) {
            continue;
        }
        let description = fields
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let references = fields
            .get("references")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter(|item| is_non_empty_string(item))
                    .filter_map(|item| item.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        result.push(CleEventRecord {
            id,
            event_type: event_type.to_owned(),
            effective: effective.to_owned(),
            description,
            references,
        });
    }
    Ok(result)
}

pub fn open_eox_findings(
    input: &Value,
    root: &str,
    file: &str,
    purl: &str,
    version: &str,
    as_of: &str,
) -> CoreResult<Vec<DetectorFinding>> {
    let read = read_open_eox(
        input,
        &ReadOptions {
            source: LOCAL_DOCUMENT_SOURCE,
            as_of: Some(as_of),
        },
    )
    .map_err(lifecycle_error)?;
    let path = relative_posix(root, file)?;
    let client = client(&read).map_err(ebb_error)?;
    let checked = client
        .check(purl, Some(version), &CheckOptions::default())
        .map_err(ebb_error)?;
    let mut matched: HashSet<String> = HashSet::new();
    if let Some(matches) = checked.get("matches").and_then(Value::as_array) {
        for item in matches {
            if let Some(rule_id) = item.get("ruleId").and_then(Value::as_str) {
                matched.insert(rule_id.to_owned());
            }
        }
    }
    let file_url = path_to_file_url(file);
    let rules = read
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut findings = Vec::new();
    for rule in rules {
        let Some(id) = rule.get("id").and_then(Value::as_str) else {
            continue;
        };
        if !matched.contains(id) {
            continue;
        }
        let rule_id = id.to_owned();
        let title = rule
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let summary = rule
            .get("summary")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let severity_value = rule.get("severity").cloned().unwrap_or(Value::Null);
        let severity: Severity = serde_json::from_value(severity_value)
            .map_err(|error| JsError::error(error.to_string()))?;
        let deadline = rule
            .get("deadline")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let mut sources: Vec<EvidenceSource> = match rule.get("sources") {
            Some(value) => serde_json::from_value(value.clone())
                .map_err(|error| JsError::error(error.to_string()))?,
            None => Vec::new(),
        };
        for source in &mut sources {
            source.url = file_url.clone();
        }
        findings.push(DetectorFinding {
            id: format!("{rule_id}:{path}:1"),
            rule_id,
            title,
            summary,
            severity,
            confidence: None,
            location: SourceLocation {
                path: path.clone(),
                line: Some(1.0),
                column: None,
                json_pointer: None,
            },
            dependency_path: None,
            replacement: None,
            requires: None,
            deadline,
            support: None,
            sources,
            advisory_ids: None,
            usages: None,
            impact: None,
            migration: None,
            effort: None,
            packages: None,
            affected_packages: None,
        });
    }
    Ok(findings)
}

pub fn package_findings(
    root: &str,
    directory: &str,
    scanned_at: &str,
) -> CoreResult<Vec<DetectorFinding>> {
    let cle_path = js_join(&[directory, CLE_FILE_NAME]);
    let open_eox_path = js_join(&[directory, OPENEOX_FILE_NAME]);
    let cle = read_json(&cle_path)?;
    let open_eox = read_json(&open_eox_path)?;
    if cle.is_none() && open_eox.is_none() {
        return Ok(Vec::new());
    }
    let manifest = read_json(&js_join(&[directory, "package.json"]))?;
    let Some(manifest) = manifest else {
        return Ok(Vec::new());
    };
    if !is_record(&manifest) {
        return Ok(Vec::new());
    }
    let fields = manifest.as_object().expect("record");
    let Some(name) = fields
        .get("name")
        .filter(|value| is_non_empty_string(value))
        .and_then(Value::as_str)
    else {
        return Ok(Vec::new());
    };
    let Some(version) = fields
        .get("version")
        .filter(|value| is_non_empty_string(value))
        .and_then(Value::as_str)
    else {
        return Ok(Vec::new());
    };
    let Some(purl) = package_purl(name) else {
        return Ok(Vec::new());
    };

    let mut findings = Vec::new();
    let as_of: String = scanned_at.chars().take(10).collect();
    let cle_value = cle.as_ref().unwrap_or(&Value::Null);
    for event in matching_cle_events(cle_value, &purl, version, &as_of)? {
        findings.push(finding_for(
            root, &cle_path, &purl, version, &event, scanned_at,
        )?);
    }
    if let Some(value) = open_eox.as_ref() {
        match open_eox_findings(value, root, &open_eox_path, &purl, version, &as_of) {
            Ok(extra) => findings.extend(extra),
            Err(error) if error.name == "LifecycleDocumentError" => {}
            Err(error) => return Err(error),
        }
    }
    Ok(findings)
}

/// Findings from offline lifecycle documents shipped inside installed packages.
pub fn ingest_cle(root: &str, options: &CleIngestOptions) -> CoreResult<Vec<DetectorFinding>> {
    let mut findings = Vec::new();
    for directory in cle_packages(root) {
        findings.extend(package_findings(root, &directory, &options.scanned_at)?);
    }
    findings.sort_by(|left, right| locale_compare(&left.id, &right.id));
    Ok(findings)
}

/// Reads CLE and OpenEoX documents from installed packages during a repository scan.
#[derive(Clone, Debug, PartialEq)]
pub struct CleIngestDetector {
    pub api_version: &'static str,
    pub id: &'static str,
    pub inputs: DetectorInputs,
}

impl Default for CleIngestDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl CleIngestDetector {
    pub fn new() -> Self {
        Self {
            api_version: DETECTOR_API_VERSION,
            id: "cle",
            inputs: DetectorInputs {
                file_names: Some(vec![
                    CLE_FILE_NAME.to_owned(),
                    OPENEOX_FILE_NAME.to_owned(),
                    "package.json".to_owned(),
                ]),
                extensions: None,
                directories: Some(vec!["node_modules".to_owned()]),
                source_extensions: None,
            },
        }
    }

    pub fn api_version(&self) -> &str {
        self.api_version
    }

    pub fn id(&self) -> &str {
        self.id
    }

    pub fn inputs(&self) -> Option<&DetectorInputs> {
        Some(&self.inputs)
    }

    pub fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        let scanned_at = context.scanned_at.as_deref().unwrap_or(DEFAULT_SCANNED_AT);
        ingest_cle(
            &context.root,
            &CleIngestOptions {
                scanned_at: scanned_at.to_owned(),
            },
        )
    }
}

impl crate::port::engine::detect::EngineDetector for CleIngestDetector {
    fn api_version(&self) -> &str {
        self.api_version
    }

    fn id(&self) -> &str {
        self.id
    }

    fn code(&self) -> &str {
        "cle-ingest"
    }

    fn inputs(&self) -> Option<&DetectorInputs> {
        Some(&self.inputs)
    }

    fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        CleIngestDetector::scan(self, context)
    }
}

pub fn cle_detector() -> CleIngestDetector {
    CleIngestDetector::new()
}

pub fn cle_ingest_detector_scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    CleIngestDetector::new().scan(context)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_package_purls_and_deadlines() {
        assert_eq!(
            package_purl("legacy-widget"),
            Some("pkg:npm/legacy-widget".to_owned())
        );
        assert_eq!(
            package_purl("@scope/scoped-widget"),
            Some("pkg:npm/scope/scoped-widget".to_owned())
        );
        assert_eq!(package_purl(".hidden"), None);
        assert_eq!(package_purl("a..b"), None);
        assert_eq!(package_purl("bad\\name"), None);
        assert_eq!(package_purl("@scope/"), None);
        assert_eq!(
            deadline_of("2024-01-01T00:00:00Z").as_deref(),
            Some("2024-01-01")
        );
        assert_eq!(deadline_of("not a date"), None);
    }

    #[test]
    fn compares_dates_like_date_parse() {
        let scan_at = "2025-06-15T12:00:00.000Z";
        assert!(is_scheduled("2026-01-01T00:00:00Z", scan_at));
        assert!(!is_scheduled("2025-06-15T12:00:00.000Z", scan_at));
        assert!(!is_scheduled("2024-01-01T00:00:00Z", scan_at));
        assert!(!is_scheduled("not-a-date", scan_at));
        assert!(!is_scheduled("2026-01-01T00:00:00Z", "not-a-date"));
        assert!(is_scheduled("2025-06-15T12:00:01Z", scan_at));
    }

    #[test]
    fn encodes_posix_backslashes_in_file_urls() {
        #[cfg(not(windows))]
        assert_eq!(
            path_to_file_url("/repo/a\\b/cle.json"),
            "file:///repo/a%5Cb/cle.json"
        );
    }

    #[test]
    fn matches_cle_events_from_a_document() {
        let document = json!({
            "$schema": "https://tc54.org/schemas/cle/cle-1.0.0.schema.json",
            "identifier": "pkg:npm/legacy-widget",
            "updatedAt": "2024-06-01T00:00:00Z",
            "events": [
                {
                    "id": 2,
                    "type": "endOfLife",
                    "effective": "2024-01-01T00:00:00Z",
                    "published": "2023-06-01T00:00:00Z",
                    "versions": [{ "range": "vers:npm/<2.0.0" }],
                    "description": "The 1.x line is end of life; migrate to 2.x.",
                    "references": ["https://example.com/legacy-widget/eol"]
                },
                {
                    "id": 1,
                    "type": "released",
                    "effective": "2020-01-01T00:00:00Z",
                    "published": "2020-01-01T00:00:00Z",
                    "version": "1.0.0"
                }
            ]
        });
        let events =
            matching_cle_events(&document, "pkg:npm/legacy-widget", "1.2.3", "2025-06-15").unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, 2.0);
        assert_eq!(events[0].event_type, "endOfLife");
        assert_eq!(events[0].effective, "2024-01-01T00:00:00Z");
        assert_eq!(
            events[0].references,
            vec!["https://example.com/legacy-widget/eol".to_owned()]
        );
        assert!(
            matching_cle_events(&document, "pkg:npm/legacy-widget", "2.1.0", "2025-06-15")
                .unwrap()
                .is_empty()
        );
        let event = &events[0];
        let finding = finding_for(
            "/repo",
            "/repo/node_modules/legacy-widget/cle.json",
            "pkg:npm/legacy-widget",
            "1.2.3",
            event,
            "2025-06-15T12:00:00.000Z",
        )
        .unwrap();
        assert_eq!(finding.rule_id, "cle.endOfLife.npm-legacy-widget.2");
        assert_eq!(
            finding.id,
            "cle.endOfLife.npm-legacy-widget.2:node_modules/legacy-widget/cle.json:1"
        );
        assert_eq!(finding.severity, Severity::High);
        assert_eq!(finding.deadline.as_deref(), Some("2024-01-01"));
        if cfg!(windows) {
            let url = &finding.sources[0].url;
            assert!(url.starts_with("file:///"), "{url}");
            assert!(
                url.ends_with(":/repo/node_modules/legacy-widget/cle.json"),
                "{url}"
            );
        } else {
            assert_eq!(
                finding.sources[0].url,
                "file:///repo/node_modules/legacy-widget/cle.json"
            );
        }
        assert_eq!(
            finding.sources[1].url,
            "https://example.com/legacy-widget/eol"
        );
    }

    fn temporary_root(prefix: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("{prefix}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn ingests_cle_and_openeox_from_installed_packages() {
        let root = temporary_root("offing-cle-rust");
        let legacy = root.join("node_modules").join("legacy-widget");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(
            legacy.join("package.json"),
            r#"{"name":"legacy-widget","version":"1.2.3"}"#,
        )
        .unwrap();
        std::fs::write(
            legacy.join("cle.json"),
            serde_json::to_string(&json!({
                "$schema": "https://tc54.org/schemas/cle/cle-1.0.0.schema.json",
                "identifier": "pkg:npm/legacy-widget",
                "updatedAt": "2024-06-01T00:00:00Z",
                "events": [{
                    "id": 2,
                    "type": "endOfLife",
                    "effective": "2024-01-01T00:00:00Z",
                    "published": "2023-06-01T00:00:00Z",
                    "versions": [{ "range": "vers:npm/<2.0.0" }],
                    "description": "The 1.x line is end of life; migrate to 2.x.",
                    "references": ["https://example.com/legacy-widget/eol"]
                }]
            }))
            .unwrap(),
        )
        .unwrap();

        let eox = root.join("node_modules").join("eox-widget");
        std::fs::create_dir_all(&eox).unwrap();
        std::fs::write(
            eox.join("package.json"),
            r#"{"name":"dated-widget","version":"2.0.0"}"#,
        )
        .unwrap();
        std::fs::write(eox.join("cle.json"), "{}").unwrap();
        std::fs::write(
            eox.join("openeox.json"),
            serde_json::to_string(&json!({
                "identifier": "pkg:npm/dated-widget",
                "records": [{
                    "vers": "vers:npm/>=2.0.0",
                    "core": {
                        "$schema": "https://docs.oasis-open.org/openeox/eox-core/v1.0/schema/core.json",
                        "end_of_life": "2024-01-01T00:00:00Z",
                        "end_of_security_support": "tba",
                        "last_updated": "2023-01-01T00:00:00Z"
                    }
                }]
            }))
            .unwrap(),
        )
        .unwrap();

        let root_text = root.to_string_lossy().into_owned();
        let findings = ingest_cle(
            &root_text,
            &CleIngestOptions {
                scanned_at: "2025-06-15T12:00:00.000Z".to_owned(),
            },
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(findings.len(), 2);
        let cle = findings
            .iter()
            .find(|finding| finding.location.path.ends_with("cle.json"))
            .unwrap();
        assert_eq!(cle.rule_id, "cle.endOfLife.npm-legacy-widget.2");
        assert_eq!(cle.severity, Severity::High);
        assert_eq!(cle.deadline.as_deref(), Some("2024-01-01"));
        assert_eq!(
            cle.sources[0].url,
            path_to_file_url(&legacy.join("cle.json").to_string_lossy())
        );
        let eox_finding = findings
            .iter()
            .find(|finding| finding.location.path.ends_with("openeox.json"))
            .unwrap();
        assert_eq!(eox_finding.deadline.as_deref(), Some("2024-01-01"));
        assert_eq!(
            eox_finding.sources[0].pointer.as_deref(),
            Some("/records/0/core/end_of_life")
        );
        assert_eq!(
            eox_finding.sources[0].url,
            path_to_file_url(&eox.join("openeox.json").to_string_lossy())
        );
    }

    #[test]
    fn ignores_malformed_and_withdrawn_cle_events() {
        assert!(
            matching_cle_events(&json!(null), "pkg:npm/a", "1.0.0", "2025-01-01")
                .unwrap()
                .is_empty()
        );
        assert!(
            matching_cle_events(&json!({"events": [1]}), "pkg:npm/a", "1.0.0", "2025-01-01")
                .unwrap()
                .is_empty()
        );
        let document = json!({
            "$schema": "https://tc54.org/schemas/cle/cle-1.0.0.schema.json",
            "identifier": "pkg:npm/a",
            "updatedAt": "2024-01-01T00:00:00Z",
            "events": [
                { "id": 2, "type": "withdrawn", "effective": "2025-01-01T00:00:00Z", "published": "2024-01-01T00:00:00Z", "eventId": 1 },
                { "id": 1, "type": "endOfLife", "effective": "2024-01-01T00:00:00Z", "published": "2024-01-01T00:00:00Z", "versions": [{ "range": "vers:npm/*" }] }
            ]
        });
        assert!(
            matching_cle_events(&document, "pkg:npm/a", "1.0.0", "2025-06-15")
                .unwrap()
                .is_empty()
        );
    }
}
