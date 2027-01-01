//! Port of `src/action-tracking-issue.ts`.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::port::collation::locale_compare;
use crate::port::required::{CoreResult, JsError, js_number, js_string, js_trim};
use crate::port::treemap::{severity_name, severity_rank};
use crate::types::{Finding, Severity};

/// Hidden marker that identifies the one issue Offing owns.
pub const TRACKING_ISSUE_MARKER: &str = "<!-- offing-tracking-issue -->";
pub const TRACKING_ISSUE_TITLE: &str = "Offing lifecycle tracking";
const SNAPSHOT_SCHEMA: &str = "offing.tracking.v1";
const REPOSITORY_LIST_LIMIT: u32 = 10;
/// GitHub caps issue bodies at 65,536 characters; keep a margin and shorten the findings tables first.
pub const TRACKING_ISSUE_BODY_LIMIT: usize = 60_000;

fn serialize_option_number<S: Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(number) => velella_ebb::validate::js::number(*number).serialize(serializer),
        None => serializer.serialize_none(),
    }
}

fn severity_from_str(value: &str) -> Option<Severity> {
    match value {
        "info" => Some(Severity::Info),
        "low" => Some(Severity::Low),
        "medium" => Some(Severity::Medium),
        "high" => Some(Severity::High),
        "critical" => Some(Severity::Critical),
        _ => None,
    }
}

fn is_truthy_number(value: f64) -> bool {
    value != 0.0 && !value.is_nan()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingFinding {
    pub id: String,
    pub rule_id: String,
    pub title: String,
    pub severity: Severity,
    pub path: String,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_option_number"
    )]
    pub line: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
}

/// The last run's findings, stored as a hidden marker.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingSnapshot {
    pub schema_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    pub findings: Vec<TrackingFinding>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingIssueOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_url: Option<String>,
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub ref_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
    pub today: String,
}

impl TrackingIssueOptions {
    pub fn from_value(value: &Value) -> Self {
        let get = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
        Self {
            repository: get("repository"),
            server_url: get("serverUrl"),
            ref_name: get("ref"),
            path_prefix: get("pathPrefix"),
            today: value
                .get("today")
                .and_then(Value::as_str)
                .unwrap_or("undefined")
                .to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingIssueTarget {
    pub api_url: String,
    pub repository: String,
    pub token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_url: Option<String>,
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub ref_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
}

impl TrackingIssueTarget {
    pub fn from_value(value: &Value) -> CoreResult<Self> {
        serde_json::from_value(value.clone())
            .map_err(|error| JsError::type_error(error.to_string()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackingIssueAction {
    #[serde(rename = "created")]
    Created,
    #[serde(rename = "updated")]
    Updated,
    #[serde(rename = "reopened")]
    Reopened,
    #[serde(rename = "closed")]
    Closed,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "too-large")]
    TooLarge,
}

impl TrackingIssueAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Reopened => "reopened",
            Self::Closed => "closed",
            Self::None => "none",
            Self::TooLarge => "too-large",
        }
    }
}

fn snapshot_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"<!-- offing-tracking-snapshot: ([A-Za-z0-9+/=]+) -->").unwrap()
    })
}

fn date_pattern_valid(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        && bytes[4] == b'-'
        && bytes[7] == b'-'
}

fn cell(text: &str) -> String {
    let mut flattened = String::new();
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\r' && chars.peek() == Some(&'\n') {
            chars.next();
            flattened.push(' ');
        } else if character == '\n' {
            flattened.push(' ');
        } else {
            flattened.push(character);
        }
    }
    js_trim(&flattened.replace('\\', "\\\\").replace('|', "\\|")).to_owned()
}

/// ```typescript
/// toTrackingFinding(finding: Finding): TrackingFinding
/// ```
pub fn to_tracking_finding(finding: &Finding) -> TrackingFinding {
    TrackingFinding {
        id: finding.id.clone(),
        rule_id: finding.rule_id.clone(),
        title: finding.title.clone(),
        severity: finding.severity,
        path: finding.location.path.clone(),
        line: finding.location.line.filter(|line| is_truthy_number(*line)),
        deadline: finding
            .deadline
            .clone()
            .filter(|deadline| !deadline.is_empty()),
        replacement: finding
            .replacement
            .clone()
            .filter(|replacement| !replacement.is_empty()),
    }
}

/// ```typescript
/// isTrackingFinding(value: unknown): value is TrackingFinding
/// ```
pub fn is_tracking_finding(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let strings = ["id", "ruleId", "title", "path"];
    if !strings
        .iter()
        .all(|key| object.get(*key).is_some_and(Value::is_string))
    {
        return false;
    }
    let severity_ok = object
        .get("severity")
        .and_then(Value::as_str)
        .is_some_and(|severity| severity_from_str(severity).is_some());
    if !severity_ok {
        return false;
    }
    let line_ok = matches!(object.get("line"), None | Some(Value::Number(_)));
    let string_fields = ["deadline", "replacement"];
    line_ok
        && string_fields
            .iter()
            .all(|key| matches!(object.get(*key), None | Some(Value::String(_))))
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let a = u32::from(chunk[0]);
        let b = u32::from(*chunk.get(1).unwrap_or(&0));
        let c = u32::from(*chunk.get(2).unwrap_or(&0));
        let value = (a << 16) | (b << 8) | c;
        output.push(TABLE[((value >> 18) & 63) as usize] as char);
        output.push(TABLE[((value >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            output.push(TABLE[((value >> 6) & 63) as usize] as char);
        } else {
            output.push('=');
        }
        if chunk.len() > 2 {
            output.push(TABLE[(value & 63) as usize] as char);
        } else {
            output.push('=');
        }
    }
    output
}

fn base64_decode(text: &str) -> Vec<u8> {
    let mut values = Vec::new();
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        };
        if let Some(value) = value {
            values.push(value);
        }
    }
    let mut output = Vec::new();
    let mut index = 0usize;
    while index + 4 <= values.len() {
        let a = values[index];
        let b = values[index + 1];
        let c = values[index + 2];
        let d = values[index + 3];
        output.push((a << 2) | (b >> 4));
        output.push((b << 4) | (c >> 2));
        output.push((c << 6) | d);
        index += 4;
    }
    let remaining = values.len() - index;
    if remaining >= 2 {
        let a = values[index];
        let b = values[index + 1];
        output.push((a << 2) | (b >> 4));
        if remaining == 3 {
            let c = values[index + 2];
            output.push((b << 4) | (c >> 2));
        }
    }
    output
}

/// ```typescript
/// readTrackingSnapshot(body: string): TrackingSnapshot | undefined
/// ```
pub fn read_tracking_snapshot(body: &str) -> Option<Value> {
    let encoded = snapshot_pattern()
        .captures(body)
        .and_then(|captures| captures.get(1))
        .map(|capture| capture.as_str())?;
    if encoded.is_empty() {
        return None;
    }
    let bytes = base64_decode(encoded);
    let text = String::from_utf8_lossy(&bytes);
    let parsed: Value = serde_json::from_str(&text).ok()?;
    let object = parsed.as_object()?;
    if object.get("schemaVersion").and_then(Value::as_str) != Some(SNAPSHOT_SCHEMA) {
        return None;
    }
    let findings = object.get("findings")?.as_array()?;
    if !findings.iter().all(is_tracking_finding) {
        return None;
    }
    let updated = match object.get("updated") {
        None => None,
        Some(Value::String(text)) if date_pattern_valid(text) => Some(text.clone()),
        Some(_) => return None,
    };
    let mut result = Map::new();
    result.insert(
        "schemaVersion".into(),
        Value::String(SNAPSHOT_SCHEMA.to_owned()),
    );
    if let Some(updated) = updated {
        result.insert("updated".into(), Value::String(updated));
    }
    result.insert("findings".into(), Value::Array(findings.clone()));
    Some(Value::Object(result))
}

/// ```typescript
/// isDatedFinding(finding: TrackingFinding): finding is DatedTrackingFinding
/// ```
pub fn is_dated_finding(finding: &TrackingFinding) -> bool {
    finding.deadline.is_some()
}

/// ```typescript
/// encodeSnapshot(findings: readonly TrackingFinding[], today: string): string
/// ```
pub fn encode_snapshot(findings: &[TrackingFinding], today: &str) -> String {
    let snapshot = TrackingSnapshot {
        schema_version: SNAPSHOT_SCHEMA.into(),
        updated: Some(today.to_owned()),
        findings: findings.to_vec(),
    };
    let serialized = serde_json::to_string(&snapshot).unwrap_or_default();
    base64_encode(serialized.as_bytes())
}

fn truthy_deadline(finding: &TrackingFinding) -> Option<&str> {
    finding
        .deadline
        .as_deref()
        .filter(|deadline| !deadline.is_empty())
}

/// ```typescript
/// compareFindings(left: TrackingFinding, right: TrackingFinding): number
/// ```
pub fn compare_findings(left: &TrackingFinding, right: &TrackingFinding) -> Ordering {
    let left_deadline = truthy_deadline(left);
    let right_deadline = truthy_deadline(right);
    if let (Some(left_deadline), Some(right_deadline)) = (left_deadline, right_deadline)
        && left_deadline != right_deadline
    {
        return locale_compare(left_deadline, right_deadline);
    }
    if left_deadline.is_some() && right_deadline.is_none() {
        return Ordering::Less;
    }
    if left_deadline.is_none() && right_deadline.is_some() {
        return Ordering::Greater;
    }
    let left_rank = severity_rank(&left.severity) as i64;
    let right_rank = severity_rank(&right.severity) as i64;
    let by_severity = right_rank - left_rank;
    if by_severity != 0 {
        return if by_severity < 0 {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    let by_path = locale_compare(&left.path, &right.path);
    if by_path != Ordering::Equal {
        return by_path;
    }
    let by_line = left.line.unwrap_or(0.0) - right.line.unwrap_or(0.0);
    if by_line != 0.0 && !by_line.is_nan() {
        return if by_line < 0.0 {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    locale_compare(&left.id, &right.id)
}

fn strip_leading_dot_slashes(text: &str) -> String {
    let mut rest = text;
    if let Some(after_dot) = rest.strip_prefix('.') {
        if after_dot.starts_with('/') {
            rest = after_dot.trim_start_matches('/');
        }
    } else {
        rest = rest.trim_start_matches('/');
    }
    rest.to_owned()
}

/// ```typescript
/// repositoryPath(finding: TrackingFinding, options: TrackingIssueOptions): string
/// ```
pub fn repository_path(finding: &TrackingFinding, options: &TrackingIssueOptions) -> String {
    let prefix = options.path_prefix.as_deref().map(|prefix| {
        let replaced = prefix.replace('\\', "/");
        let leading = strip_leading_dot_slashes(&replaced);
        leading.trim_end_matches('/').to_owned()
    });
    let path = match prefix.as_deref().filter(|prefix| !prefix.is_empty()) {
        Some(prefix) => format!("{prefix}/{}", finding.path),
        None => finding.path.clone(),
    };
    let replaced = path.replace('\\', "/");
    strip_leading_dot_slashes(&replaced)
}

fn encode_uri_component(text: &str) -> String {
    const KEEP: &[u8] = b"-_.!~*'()";
    let mut output = String::new();
    for byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || KEEP.contains(byte) {
            output.push(*byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

/// ```typescript
/// encodePath(path: string): string
/// ```
pub fn encode_path(path: &str) -> String {
    path.split('/')
        .map(encode_uri_component)
        .collect::<Vec<_>>()
        .join("/")
}

/// ```typescript
/// locationLabel(finding: TrackingFinding, options: TrackingIssueOptions, link: boolean): string
/// ```
pub fn location_label(
    finding: &TrackingFinding,
    options: &TrackingIssueOptions,
    link: bool,
) -> String {
    let path = repository_path(finding, options);
    let truthy_line = finding.line.filter(|line| is_truthy_number(*line));
    let label = format!(
        "{path}{}",
        truthy_line
            .map(|line| format!(":{}", js_number(line)))
            .unwrap_or_default()
    );
    let repository = options
        .repository
        .as_deref()
        .filter(|value| !value.is_empty());
    let reference = options
        .ref_name
        .as_deref()
        .filter(|value| !value.is_empty());
    if !link || repository.is_none() || reference.is_none() {
        return format!("`{label}`");
    }
    let server = options
        .server_url
        .as_deref()
        .unwrap_or("https://github.com")
        .trim_end_matches('/');
    let reference = reference
        .unwrap_or("")
        .split('/')
        .map(encode_uri_component)
        .collect::<Vec<_>>()
        .join("/");
    let line = truthy_line
        .map(|line| format!("#L{}", js_number(line)))
        .unwrap_or_default();
    format!(
        "[`{label}`]({server}/{}/blob/{reference}/{}{line})",
        repository.unwrap_or(""),
        encode_path(&path)
    )
}

fn utf16_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn render_changes_typed(
    previous: Option<&TrackingSnapshot>,
    added: &[TrackingFinding],
    resolved: &[TrackingFinding],
    options: &TrackingIssueOptions,
) -> Vec<String> {
    let Some(previous) = previous else {
        return vec![
            "## First run".into(),
            String::new(),
            "This is the first run of the tracking issue.".into(),
            String::new(),
        ];
    };
    let since = match previous
        .updated
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        Some(updated) => format!(" since the last run on {updated}"),
        None => " since the last run".into(),
    };
    if added.is_empty() && resolved.is_empty() {
        return vec![
            format!("## Changed{since}"),
            String::new(),
            "No lifecycle findings changed.".into(),
            String::new(),
        ];
    }
    let mut lines = vec![
        format!("## Changed{since}"),
        String::new(),
        format!("**{}** new, **{}** resolved.", added.len(), resolved.len()),
        String::new(),
        "| Change | Severity | Finding | Location |".into(),
        "|---|---|---|---|".into(),
    ];
    for finding in added {
        lines.push(format!(
            "| New | {} | {} | {} |",
            severity_name(&finding.severity),
            cell(&finding.title),
            location_label(finding, options, true)
        ));
    }
    for finding in resolved {
        lines.push(format!(
            "| Resolved | {} | {} | {} |",
            severity_name(&finding.severity),
            cell(&finding.title),
            location_label(finding, options, false)
        ));
    }
    lines.push(String::new());
    lines
}

/// ```typescript
/// renderChanges(previous: TrackingSnapshot | undefined, added: readonly TrackingFinding[], resolved: readonly TrackingFinding[], options: TrackingIssueOptions): string[]
/// ```
pub fn render_changes(
    previous: Option<&Value>,
    added: &[TrackingFinding],
    resolved: &[TrackingFinding],
    options: &TrackingIssueOptions,
) -> CoreResult<Vec<String>> {
    let parsed = parse_previous(previous)?;
    Ok(render_changes_typed(
        parsed.as_ref(),
        added,
        resolved,
        options,
    ))
}

/// ```typescript
/// datedTable(dated: readonly DatedTrackingFinding[], options: TrackingIssueOptions): string[]
/// ```
pub fn dated_table(dated: &[TrackingFinding], options: &TrackingIssueOptions) -> Vec<String> {
    if dated.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        "| End of life | Severity | Finding | Location | Replacement |".into(),
        "|---|---|---|---|---|".into(),
    ];
    for finding in dated {
        let deadline = finding.deadline.as_deref().unwrap_or("");
        let past = utf16_cmp(deadline, &options.today) == Ordering::Less;
        let deadline_text = format!("{deadline}{}", if past { " (past)" } else { "" });
        let replacement = finding
            .replacement
            .as_deref()
            .filter(|value| !value.is_empty())
            .map(cell)
            .unwrap_or_else(|| "—".into());
        lines.push(format!(
            "| {deadline_text} | {} | {} | {} | {replacement} |",
            severity_name(&finding.severity),
            cell(&finding.title),
            location_label(finding, options, true)
        ));
    }
    lines.push(String::new());
    lines
}

/// ```typescript
/// undatedTable(undated: readonly TrackingFinding[], options: TrackingIssueOptions): string[]
/// ```
pub fn undated_table(undated: &[TrackingFinding], options: &TrackingIssueOptions) -> Vec<String> {
    if undated.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        "## Findings without an end-of-life date".into(),
        String::new(),
        "| Severity | Finding | Location | Replacement |".into(),
        "|---|---|---|---|".into(),
    ];
    for finding in undated {
        let replacement = finding
            .replacement
            .as_deref()
            .filter(|value| !value.is_empty())
            .map(cell)
            .unwrap_or_else(|| "—".into());
        lines.push(format!(
            "| {} | {} | {} | {replacement} |",
            severity_name(&finding.severity),
            cell(&finding.title),
            location_label(finding, options, true)
        ));
    }
    lines.push(String::new());
    lines
}

/// ```typescript
/// renderFindings(findings: readonly TrackingFinding[], options: TrackingIssueOptions, shown = findings.length): string[]
/// ```
pub fn render_findings(
    findings: &[TrackingFinding],
    options: &TrackingIssueOptions,
    shown: Option<usize>,
) -> Vec<String> {
    if findings.is_empty() {
        return vec![
            "## No lifecycle findings".into(),
            String::new(),
            format!(
                "Nothing to track as of {}. This issue closes itself; a later run reopens it if findings return.",
                options.today
            ),
            String::new(),
        ];
    }
    let mut sorted = findings.to_vec();
    sorted.sort_by(compare_findings);
    let shown = shown.unwrap_or(sorted.len()).min(sorted.len());
    let visible = &sorted[..shown];
    let dated: Vec<TrackingFinding> = visible
        .iter()
        .filter(|finding| is_dated_finding(finding))
        .cloned()
        .collect();
    let undated: Vec<TrackingFinding> = visible
        .iter()
        .filter(|finding| finding.deadline.is_none())
        .cloned()
        .collect();
    let passed = findings
        .iter()
        .filter(|finding| {
            finding
                .deadline
                .as_deref()
                .is_some_and(|deadline| utf16_cmp(deadline, &options.today) == Ordering::Less)
        })
        .count();
    let reached = if passed == 0 {
        String::new()
    } else {
        format!(
            "; **{passed}** {} reached the end-of-life date",
            if passed == 1 { "has" } else { "have" }
        )
    };
    let mut lines = vec![
        "## Findings by end-of-life date".into(),
        String::new(),
        format!(
            "**{}** lifecycle finding{}{reached}.",
            findings.len(),
            if findings.len() == 1 { "" } else { "s" }
        ),
        String::new(),
    ];
    lines.extend(dated_table(&dated, options));
    lines.extend(undated_table(&undated, options));
    let hidden = findings.len() - visible.len();
    if hidden > 0 {
        lines.push(format!(
            "…and {hidden} more finding{}; the hidden snapshot still tracks every finding.",
            if hidden == 1 { "" } else { "s" }
        ));
        lines.push(String::new());
    }
    lines.push("Run `npx @velella/offing scan .` for evidence and migration steps.".into());
    lines.push(String::new());
    lines
}

fn tracking_finding_from_value(value: &Value) -> Option<TrackingFinding> {
    let object = value.as_object()?;
    let string = |key: &str| object.get(key)?.as_str().map(str::to_owned);
    let severity = severity_from_str(object.get("severity")?.as_str()?)?;
    let line = match object.get("line") {
        None => None,
        Some(Value::Number(number)) => Some(number.as_f64()?),
        Some(_) => return None,
    };
    let optional_string = |key: &str| match object.get(key) {
        None => Some(None),
        Some(Value::String(text)) => Some(Some(text.clone())),
        Some(_) => None,
    };
    Some(TrackingFinding {
        id: string("id")?,
        rule_id: string("ruleId")?,
        title: string("title")?,
        severity,
        path: string("path")?,
        line,
        deadline: optional_string("deadline")?,
        replacement: optional_string("replacement")?,
    })
}

fn parse_previous(previous: Option<&Value>) -> CoreResult<Option<TrackingSnapshot>> {
    let Some(previous) = previous else {
        return Ok(None);
    };
    if previous.is_null() {
        return Ok(None);
    }
    let object = previous
        .as_object()
        .ok_or_else(|| JsError::type_error("previous tracking snapshot must be an object"))?;
    let updated = match object.get("updated") {
        None => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(_) => None,
    };
    let findings = object
        .get("findings")
        .and_then(Value::as_array)
        .ok_or_else(|| JsError::type_error("previous tracking snapshot needs findings"))?
        .iter()
        .map(|item| {
            tracking_finding_from_value(item).ok_or_else(|| {
                JsError::type_error("previous tracking snapshot has an invalid finding")
            })
        })
        .collect::<CoreResult<Vec<_>>>()?;
    Ok(Some(TrackingSnapshot {
        schema_version: SNAPSHOT_SCHEMA.into(),
        updated,
        findings,
    }))
}

fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The tracking issue body: the two hidden markers, what changed, and every finding by end-of-life date.
pub fn render_tracking_issue(
    findings: &[Finding],
    previous: Option<&Value>,
    options: &TrackingIssueOptions,
) -> CoreResult<String> {
    let mut current: Vec<TrackingFinding> = findings.iter().map(to_tracking_finding).collect();
    current.sort_by(compare_findings);
    let parsed_previous = parse_previous(previous)?;
    let known: HashSet<&str> = parsed_previous
        .as_ref()
        .map(|snapshot| {
            snapshot
                .findings
                .iter()
                .map(|finding| finding.id.as_str())
                .collect()
        })
        .unwrap_or_default();
    let current_ids: HashSet<&str> = current.iter().map(|finding| finding.id.as_str()).collect();
    let added: Vec<TrackingFinding> = current
        .iter()
        .filter(|finding| !known.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let mut resolved: Vec<TrackingFinding> = parsed_previous
        .as_ref()
        .map(|snapshot| {
            snapshot
                .findings
                .iter()
                .filter(|finding| !current_ids.contains(finding.id.as_str()))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    resolved.sort_by(compare_findings);
    let snapshot = format!(
        "{TRACKING_ISSUE_MARKER}\n<!-- offing-tracking-snapshot: {} -->\n\n",
        encode_snapshot(&current, &options.today)
    );
    let render = |shown: usize| -> String {
        let mut lines = vec![
            format!("_Updated by Offing on {}._", options.today),
            String::new(),
        ];
        lines.extend(render_changes_typed(
            parsed_previous.as_ref(),
            &added,
            &resolved,
            options,
        ));
        lines.extend(render_findings(&current, options, Some(shown)));
        format!("{snapshot}{}", lines.join("\n"))
    };
    let full = render(current.len());
    if js_length(&full) <= TRACKING_ISSUE_BODY_LIMIT {
        return Ok(full);
    }
    let mut low = 0usize;
    let mut high = current.len();
    while low < high {
        let middle = (low + high).div_ceil(2);
        if js_length(&render(middle)) <= TRACKING_ISSUE_BODY_LIMIT {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    Ok(render(low))
}

/// ```typescript
/// trackingIssueEventAllowed(eventName: string | undefined): boolean
/// ```
pub fn tracking_issue_event_allowed(event_name: Option<&str>) -> bool {
    matches!(event_name, None | Some("schedule" | "workflow_dispatch"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }

    pub fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn json(&self) -> CoreResult<Value> {
        serde_json::from_slice(&self.body).map_err(|error| JsError::syntax_error(error.to_string()))
    }
}

pub trait HttpTransport: Send + Sync {
    fn request(&self, request: &HttpRequest) -> Result<HttpResponse, String>;
}

impl<F> HttpTransport for F
where
    F: Fn(&HttpRequest) -> Result<HttpResponse, String> + Send + Sync,
{
    fn request(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        self(request)
    }
}

pub struct NetworkTransport;

impl HttpTransport for NetworkTransport {
    fn request(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        #[cfg(feature = "network")]
        {
            use std::time::Duration;
            let config = ureq::config::Config::builder()
                .http_status_as_error(false)
                .timeout_global(Some(Duration::from_secs(30)))
                .build();
            let agent: ureq::Agent = config.into();
            let read =
                |mut response: ureq::http::Response<ureq::Body>| -> Result<HttpResponse, String> {
                    let status = response.status().as_u16();
                    let bytes = response
                        .body_mut()
                        .with_config()
                        .limit(8 * 1024 * 1024)
                        .read_to_vec()
                        .map_err(|error| error.to_string())?;
                    Ok(HttpResponse::new(status, bytes))
                };
            match request.method.as_str() {
                "GET" => {
                    let mut builder = agent.get(&request.url);
                    for (name, value) in &request.headers {
                        builder = builder.header(name.as_str(), value.as_str());
                    }
                    builder
                        .call()
                        .map_err(|error| error.to_string())
                        .and_then(read)
                }
                "POST" => {
                    let mut builder = agent.post(&request.url);
                    for (name, value) in &request.headers {
                        builder = builder.header(name.as_str(), value.as_str());
                    }
                    builder
                        .send(request.body.as_deref().unwrap_or(""))
                        .map_err(|error| error.to_string())
                        .and_then(read)
                }
                "PATCH" => {
                    let mut builder = agent.patch(&request.url);
                    for (name, value) in &request.headers {
                        builder = builder.header(name.as_str(), value.as_str());
                    }
                    builder
                        .send(request.body.as_deref().unwrap_or(""))
                        .map_err(|error| error.to_string())
                        .and_then(read)
                }
                other => Err(format!("unsupported HTTP method {other}")),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = request;
            Err("network feature is disabled".into())
        }
    }
}

pub fn default_transport() -> &'static dyn HttpTransport {
    static TRANSPORT: NetworkTransport = NetworkTransport;
    &TRANSPORT
}

/// ```typescript
/// githubRequest(target: TrackingIssueTarget, method: string, path: string, body?: unknown): Promise<unknown>
/// ```
pub fn github_request(
    target: &TrackingIssueTarget,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> CoreResult<Value> {
    github_request_with(default_transport(), target, method, path, body)
}

pub fn github_request_with(
    transport: &dyn HttpTransport,
    target: &TrackingIssueTarget,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> CoreResult<Value> {
    let mut headers = vec![
        (
            "authorization".to_owned(),
            format!("Bearer {}", target.token),
        ),
        (
            "accept".to_owned(),
            "application/vnd.github+json".to_owned(),
        ),
        ("x-github-api-version".to_owned(), "2022-11-28".to_owned()),
    ];
    let serialized = match body {
        Some(body) => {
            headers.push(("content-type".to_owned(), "application/json".to_owned()));
            Some(serde_json::to_string(body).map_err(|error| JsError::error(error.to_string()))?)
        }
        None => None,
    };
    let request = HttpRequest {
        url: format!("{}{}", target.api_url, path),
        method: method.to_owned(),
        headers,
        body: serialized,
    };
    let response = transport.request(&request).map_err(JsError::type_error)?;
    if !response.is_ok() {
        return Err(JsError::error(format!(
            "GitHub API {method} {path} failed with {}",
            response.status
        )));
    }
    response.json()
}

#[derive(Clone, Debug, PartialEq)]
pub struct FindMarkedIssue {
    pub issue: Option<Value>,
    pub exhausted: bool,
}

/// ```typescript
/// findMarkedIssue<Issue extends GitHubIssue>(loadPage: (page: number) => Promise<Issue[]>, marker: string, owns: (candidate: Issue) => boolean = () => true): Promise<{ issue?: Issue; exhausted: boolean }>
/// ```
pub fn find_marked_issue<F>(
    load_page: F,
    marker: &str,
    owns: Option<&dyn Fn(&Value) -> bool>,
) -> CoreResult<FindMarkedIssue>
where
    F: Fn(u32) -> CoreResult<Vec<Value>>,
{
    for page in 1..=REPOSITORY_LIST_LIMIT {
        let issues = load_page(page)?;
        let found = issues.iter().find(|candidate| {
            candidate.get("pull_request").is_none()
                && candidate
                    .get("body")
                    .and_then(Value::as_str)
                    .is_some_and(|body| body.contains(marker))
                && owns.is_none_or(|owns| owns(candidate))
        });
        if let Some(issue) = found {
            return Ok(FindMarkedIssue {
                issue: Some(issue.clone()),
                exhausted: false,
            });
        }
        if issues.len() < 100 {
            return Ok(FindMarkedIssue {
                issue: None,
                exhausted: false,
            });
        }
    }
    Ok(FindMarkedIssue {
        issue: None,
        exhausted: true,
    })
}

/// ```typescript
/// findTrackingIssue(target: TrackingIssueTarget): Promise<GitHubIssue | undefined>
/// ```
pub fn find_tracking_issue(target: &TrackingIssueTarget) -> CoreResult<Option<Value>> {
    find_tracking_issue_with(default_transport(), target)
}

pub fn find_tracking_issue_with(
    transport: &dyn HttpTransport,
    target: &TrackingIssueTarget,
) -> CoreResult<Option<Value>> {
    let base = format!(
        "/repos/{}/issues?state=all&sort=updated&direction=desc&per_page=100",
        target.repository
    );
    let found = find_marked_issue(
        |page| {
            let path = format!("{base}&page={page}");
            let response = github_request_with(transport, target, "GET", &path, None)?;
            match response {
                Value::Array(items) => Ok(items),
                _ => Err(JsError::type_error("issues.find is not a function")),
            }
        },
        TRACKING_ISSUE_MARKER,
        None,
    )?;
    Ok(found.issue)
}

fn issue_number(issue: &Value) -> String {
    js_string(issue.get("number"))
}

/// Creates the one tracking issue, updates it, closes it, or reopens it.
pub fn upsert_tracking_issue(
    target: &TrackingIssueTarget,
    findings: &[Finding],
    today: &str,
) -> CoreResult<TrackingIssueAction> {
    upsert_tracking_issue_with(default_transport(), target, findings, today)
}

pub fn upsert_tracking_issue_with(
    transport: &dyn HttpTransport,
    target: &TrackingIssueTarget,
    findings: &[Finding],
    today: &str,
) -> CoreResult<TrackingIssueAction> {
    let existing = find_tracking_issue_with(transport, target)?;
    let previous = existing
        .as_ref()
        .and_then(|issue| issue.get("body"))
        .and_then(Value::as_str)
        .filter(|body| !body.is_empty())
        .and_then(read_tracking_snapshot);
    let options = TrackingIssueOptions {
        repository: Some(target.repository.clone()),
        server_url: target.server_url.clone().filter(|value| !value.is_empty()),
        ref_name: target.ref_name.clone().filter(|value| !value.is_empty()),
        path_prefix: target.path_prefix.clone().filter(|value| !value.is_empty()),
        today: today.to_owned(),
    };
    let body = render_tracking_issue(findings, previous.as_ref(), &options)?;
    if js_length(&body) > TRACKING_ISSUE_BODY_LIMIT {
        return Ok(TrackingIssueAction::TooLarge);
    }
    let issues = format!("/repos/{}/issues", target.repository);
    if findings.is_empty() {
        let closed = existing
            .as_ref()
            .is_none_or(|issue| issue.get("state").and_then(Value::as_str) == Some("closed"));
        if closed {
            return Ok(TrackingIssueAction::None);
        }
        let issue = existing.as_ref().unwrap();
        github_request_with(
            transport,
            target,
            "PATCH",
            &format!("{issues}/{}", issue_number(issue)),
            Some(&json!({"body": body, "state": "closed"})),
        )?;
        return Ok(TrackingIssueAction::Closed);
    }
    let Some(existing) = existing else {
        github_request_with(
            transport,
            target,
            "POST",
            &issues,
            Some(&json!({"title": TRACKING_ISSUE_TITLE, "body": body})),
        )?;
        return Ok(TrackingIssueAction::Created);
    };
    let was_closed = existing.get("state").and_then(Value::as_str) == Some("closed");
    let payload = if was_closed {
        json!({"body": body, "state": "open"})
    } else {
        json!({"body": body})
    };
    github_request_with(
        transport,
        target,
        "PATCH",
        &format!("{issues}/{}", issue_number(&existing)),
        Some(&payload),
    )?;
    Ok(if was_closed {
        TrackingIssueAction::Reopened
    } else {
        TrackingIssueAction::Updated
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Confidence, SourceLocation};
    use serde_json::json;
    use std::sync::Mutex;

    fn finding(
        id: &str,
        severity: Severity,
        title: &str,
        path: &str,
        line: Option<f64>,
        deadline: Option<&str>,
        replacement: Option<&str>,
    ) -> Finding {
        Finding {
            id: id.into(),
            rule_id: id.split(':').next().unwrap_or("rule").into(),
            detector: "npm".into(),
            title: title.into(),
            summary: "summary".into(),
            severity,
            confidence: Confidence::Exact,
            location: SourceLocation {
                path: path.into(),
                line,
                column: None,
                json_pointer: None,
            },
            dependency_path: None,
            replacement: replacement.map(str::to_owned),
            requires: None,
            deadline: deadline.map(str::to_owned),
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

    fn options() -> TrackingIssueOptions {
        TrackingIssueOptions {
            repository: Some("o/r".into()),
            server_url: Some("https://github.com".into()),
            ref_name: Some("abc".into()),
            path_prefix: None,
            today: "2026-10-29".into(),
        }
    }

    #[test]
    fn renders_issue_with_snapshot_tables_and_escapes() {
        let body = render_tracking_issue(
            &[
                finding(
                    "later:1",
                    Severity::High,
                    "Later",
                    "package.json",
                    Some(7.0),
                    Some("2026-02-01"),
                    Some("node@22"),
                ),
                finding(
                    "sooner:1",
                    Severity::Critical,
                    "Sooner",
                    "Dockerfile",
                    Some(2.0),
                    Some("2026-01-01"),
                    None,
                ),
                finding(
                    "undated:1",
                    Severity::Low,
                    "No date",
                    "a/package.json",
                    None,
                    None,
                    None,
                ),
                finding(
                    "escaped:1",
                    Severity::Low,
                    "Back\\slash | pipe",
                    "package.json",
                    Some(9.0),
                    Some("2026-04-01"),
                    Some("a\\b | c"),
                ),
            ],
            None,
            &options(),
        )
        .unwrap();
        assert!(
            body.starts_with("<!-- offing-tracking-issue -->\n<!-- offing-tracking-snapshot: ")
        );
        assert!(body.contains("Back\\\\slash \\| pipe"));
        assert!(body.contains("a\\\\b \\| c"));
        assert!(body.contains("## First run"));
        assert!(
            body.contains("**4** lifecycle findings; **3** have reached the end-of-life date.")
        );
        assert!(
            body.find("| 2026-01-01 (past) | critical | Sooner |")
                .unwrap()
                < body.find("| 2026-02-01 (past) | high | Later |").unwrap()
        );
        assert!(
            body.find("Later").unwrap()
                < body
                    .find("## Findings without an end-of-life date")
                    .unwrap()
        );
        assert!(body.contains(
            "| [`package.json:7`](https://github.com/o/r/blob/abc/package.json#L7) | node@22 |"
        ));
        assert!(body.contains(
            "| [`a/package.json`](https://github.com/o/r/blob/abc/a/package.json) | — |"
        ));
        let snapshot = read_tracking_snapshot(&body).unwrap();
        assert_eq!(snapshot["updated"], json!("2026-10-29"));
        let ids: Vec<&str> = snapshot["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["sooner:1", "later:1", "escaped:1", "undated:1"]);
    }

    #[test]
    fn reports_changes_and_empty_scans() {
        let first = finding(
            "a:1",
            Severity::High,
            "First",
            "package.json",
            Some(1.0),
            Some("2026-01-01"),
            None,
        );
        let second = finding(
            "b:1",
            Severity::Low,
            "Second",
            "Dockerfile",
            Some(2.0),
            Some("2026-02-01"),
            None,
        );
        let third = finding(
            "c:1",
            Severity::Critical,
            "Third",
            ".nvmrc",
            Some(1.0),
            Some("2026-03-01"),
            None,
        );
        let previous = read_tracking_snapshot(
            &render_tracking_issue(&[first.clone(), second.clone()], None, &options()).unwrap(),
        )
        .unwrap();
        let mut updated_options = options();
        updated_options.today = "2026-11-05".into();
        let body =
            render_tracking_issue(&[second.clone(), third], Some(&previous), &updated_options)
                .unwrap();
        assert!(body.contains("## Changed since the last run on 2026-10-29"));
        assert!(body.contains("**1** new, **1** resolved."));
        assert!(body.contains(
            "| New | critical | Third | [`.nvmrc:1`](https://github.com/o/r/blob/abc/.nvmrc#L1) |"
        ));
        assert!(body.contains("| Resolved | high | First | `package.json:1` |"));
        let unchanged = render_tracking_issue(
            &[first.clone(), second.clone()],
            Some(&previous),
            &updated_options,
        )
        .unwrap();
        assert!(unchanged.contains("No lifecycle findings changed."));
        let previous_single =
            read_tracking_snapshot(&render_tracking_issue(&[first], None, &options()).unwrap())
                .unwrap();
        let empty = render_tracking_issue(&[], Some(&previous_single), &updated_options).unwrap();
        assert!(empty.contains("## No lifecycle findings"));
        assert!(empty.contains("Nothing to track as of 2026-11-05."));
        assert!(empty.contains("**0** new, **1** resolved."));
        assert!(read_tracking_snapshot(&empty).is_some());
    }

    #[test]
    fn path_prefix_and_shortening_keep_snapshot() {
        let mut prefixed = options();
        prefixed.path_prefix = Some("services/api".into());
        let body = render_tracking_issue(
            &[finding(
                "a:1",
                Severity::High,
                "One",
                "package.json",
                Some(3.0),
                None,
                None,
            )],
            None,
            &prefixed,
        )
        .unwrap();
        assert!(body.contains(
            "[`services/api/package.json:3`](https://github.com/o/r/blob/abc/services/api/package.json#L3)"
        ));

        let many: Vec<Finding> = (0..150)
            .map(|index| {
                finding(
                    &format!("r{index}:1"),
                    Severity::Medium,
                    &format!("Long finding {index} {}", "x".repeat(150)),
                    &format!("package-{index}.json"),
                    Some(1.0),
                    Some("2026-01-01"),
                    None,
                )
            })
            .collect();
        let body = render_tracking_issue(&many, None, &options()).unwrap();
        assert!(js_length(&body) <= TRACKING_ISSUE_BODY_LIMIT);
        let snapshot = read_tracking_snapshot(&body).unwrap();
        assert_eq!(snapshot["findings"].as_array().unwrap().len(), many.len());
        let rows = body
            .lines()
            .filter(|line| line.starts_with("| 2026-01-01 (past) |"))
            .count();
        assert!(rows > 0 && rows < many.len());
        assert!(body.contains("…and "));
    }

    #[test]
    fn snapshots_round_trip_and_reject_malformed_markers() {
        assert_eq!(
            encode_snapshot(
                &[TrackingFinding {
                    id: "a:1".into(),
                    rule_id: "rule".into(),
                    title: "One".into(),
                    severity: Severity::High,
                    path: "package.json".into(),
                    line: Some(3.0),
                    deadline: None,
                    replacement: None,
                }],
                "2026-10-29",
            ),
            "eyJzY2hlbWFWZXJzaW9uIjoib2ZmaW5nLnRyYWNraW5nLnYxIiwidXBkYXRlZCI6IjIwMjYtMTAtMjkiLCJmaW5kaW5ncyI6W3siaWQiOiJhOjEiLCJydWxlSWQiOiJydWxlIiwidGl0bGUiOiJPbmUiLCJzZXZlcml0eSI6ImhpZ2giLCJwYXRoIjoicGFja2FnZS5qc29uIiwibGluZSI6M31dfQ=="
        );
        let snapshot = TrackingSnapshot {
            schema_version: SNAPSHOT_SCHEMA.into(),
            updated: Some("2026-10-29".into()),
            findings: vec![TrackingFinding {
                id: "a:1".into(),
                rule_id: "a".into(),
                title: "Back\\slash".into(),
                severity: Severity::High,
                path: "package.json".into(),
                line: Some(1.0),
                deadline: Some("2026-01-01".into()),
                replacement: None,
            }],
        };
        let encoded = base64_encode(serde_json::to_string(&snapshot).unwrap().as_bytes());
        let body = format!("<!-- offing-tracking-snapshot: {encoded} -->");
        let decoded = read_tracking_snapshot(&body).unwrap();
        assert_eq!(decoded["updated"], json!("2026-10-29"));
        assert_eq!(decoded["findings"][0]["title"], json!("Back\\slash"));
        assert_eq!(
            decode_snapshot(&encode_snapshot(&snapshot.findings, "2026-10-29")),
            serde_json::to_value(&snapshot).unwrap()
        );
        assert_eq!(read_tracking_snapshot("no marker"), None);
        assert_eq!(
            read_tracking_snapshot("<!-- offing-tracking-snapshot: !!! -->"),
            None
        );
        assert_eq!(
            read_tracking_snapshot(
                "<!-- offing-tracking-snapshot: eyJzY2hlbWFWZXJzaW9uIjoieCIsImZpbmRpbmdzIjpbXX0= -->"
            ),
            None
        );
        let bad_date = base64_encode(
            serde_json::to_string(&json!({
                "schemaVersion": SNAPSHOT_SCHEMA,
                "updated": "2026-1-1",
                "findings": []
            }))
            .unwrap()
            .as_bytes(),
        );
        assert_eq!(
            read_tracking_snapshot(&format!("<!-- offing-tracking-snapshot: {bad_date} -->")),
            None
        );
    }

    fn decode_snapshot(encoded: &str) -> Value {
        let bytes = base64_decode(encoded);
        serde_json::from_slice(&bytes).unwrap()
    }

    #[test]
    fn event_allow_list_matches_scheduled_runs() {
        assert!(tracking_issue_event_allowed(None));
        assert!(tracking_issue_event_allowed(Some("schedule")));
        assert!(tracking_issue_event_allowed(Some("workflow_dispatch")));
        assert!(!tracking_issue_event_allowed(Some("pull_request")));
        assert!(!tracking_issue_event_allowed(Some("push")));
    }

    struct MockGitHub {
        issues: Mutex<Vec<Value>>,
        requests: Mutex<Vec<(String, String, Value)>>,
        next: Mutex<u64>,
    }

    impl MockGitHub {
        fn new() -> Self {
            Self {
                issues: Mutex::new(Vec::new()),
                requests: Mutex::new(Vec::new()),
                next: Mutex::new(1),
            }
        }
    }

    impl HttpTransport for MockGitHub {
        fn request(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
            let body = request
                .body
                .as_deref()
                .and_then(|body| serde_json::from_str::<Value>(body).ok())
                .unwrap_or(Value::Null);
            let path = request.url.trim_start_matches("https://api.github.com");
            self.requests.lock().unwrap().push((
                request.method.clone(),
                path.to_owned(),
                body.clone(),
            ));
            if request.method == "GET" && path.starts_with("/repos/o/r/issues?") {
                return Ok(HttpResponse::new(
                    200,
                    serde_json::to_vec(&*self.issues.lock().unwrap()).unwrap(),
                ));
            }
            if request.method == "POST" && path == "/repos/o/r/issues" {
                let mut next = self.next.lock().unwrap();
                let number = *next;
                *next += 1;
                let issue = json!({
                    "number": number,
                    "state": "open",
                    "title": body["title"],
                    "body": body["body"]
                });
                self.issues.lock().unwrap().push(issue.clone());
                return Ok(HttpResponse::new(201, serde_json::to_vec(&issue).unwrap()));
            }
            if request.method == "PATCH"
                && let Some(rest) = path.strip_prefix("/repos/o/r/issues/")
                && let Ok(number) = rest.parse::<u64>()
            {
                let mut issues = self.issues.lock().unwrap();
                if let Some(issue) = issues
                    .iter_mut()
                    .find(|issue| issue["number"].as_u64() == Some(number))
                {
                    if let Some(state) = body.get("state") {
                        issue["state"] = state.clone();
                    }
                    if let Some(issue_body) = body.get("body") {
                        issue["body"] = issue_body.clone();
                    }
                    return Ok(HttpResponse::new(200, serde_json::to_vec(issue).unwrap()));
                }
            }
            Ok(HttpResponse::new(404, "{}"))
        }
    }

    fn target() -> TrackingIssueTarget {
        TrackingIssueTarget {
            api_url: "https://api.github.com".into(),
            repository: "o/r".into(),
            token: "t".into(),
            server_url: None,
            ref_name: None,
            path_prefix: None,
        }
    }

    #[test]
    fn github_requests_set_headers_and_report_failures() {
        let requests = Mutex::new(Vec::new());
        let transport = |request: &HttpRequest| {
            requests.lock().unwrap().push(request.clone());
            Ok(HttpResponse::new(200, "{\"ok\":true}"))
        };
        let value = github_request_with(
            &transport,
            &target(),
            "POST",
            "/repos/o/r/issues",
            Some(&json!({"title": "T", "body": "B"})),
        )
        .unwrap();
        assert_eq!(value, json!({"ok": true}));
        let captured = requests.lock().unwrap();
        assert_eq!(captured[0].url, "https://api.github.com/repos/o/r/issues");
        assert_eq!(captured[0].headers[0].0, "authorization");
        assert_eq!(captured[0].headers[0].1, "Bearer t");
        assert_eq!(captured[0].headers[3].0, "content-type");
        assert_eq!(
            captured[0].body.as_deref(),
            Some("{\"title\":\"T\",\"body\":\"B\"}")
        );
        drop(captured);
        let failing = |_request: &HttpRequest| Ok(HttpResponse::new(422, "{}"));
        let error = github_request_with(&failing, &target(), "PATCH", "/x", None).unwrap_err();
        assert_eq!(error.name, "Error");
        assert_eq!(error.message, "GitHub API PATCH /x failed with 422");
    }

    #[test]
    fn paging_search_handles_prs_marker_ownership_and_exhaustion() {
        let page_calls = Mutex::new(0u32);
        let found = find_marked_issue(
            |page| {
                *page_calls.lock().unwrap() = page;
                if page == 1 {
                    Ok(vec![
                        json!({"number": 1, "state": "open", "pull_request": {}, "body": TRACKING_ISSUE_MARKER}),
                        json!({"number": 2, "state": "open", "body": TRACKING_ISSUE_MARKER}),
                    ])
                } else {
                    Ok(Vec::new())
                }
            },
            TRACKING_ISSUE_MARKER,
            Some(&|candidate: &Value| candidate["number"] == json!(2)),
        )
        .unwrap();
        assert_eq!(found.issue.unwrap()["number"], json!(2));
        assert!(!found.exhausted);
        assert_eq!(*page_calls.lock().unwrap(), 1);

        let exhausted = find_marked_issue(
            |_page| {
                Ok((0..100)
                    .map(|_| json!({"number": 1, "state": "open"}))
                    .collect())
            },
            TRACKING_ISSUE_MARKER,
            None,
        )
        .unwrap();
        assert!(exhausted.issue.is_none());
        assert!(exhausted.exhausted);
    }

    #[test]
    fn upsert_creates_updates_closes_and_reopens_one_issue() {
        let transport = MockGitHub::new();
        let first = finding(
            "a:1",
            Severity::High,
            "First",
            "package.json",
            Some(1.0),
            Some("2026-01-01"),
            None,
        );
        assert_eq!(
            upsert_tracking_issue_with(
                &transport,
                &target(),
                std::slice::from_ref(&first),
                "2026-10-29"
            )
            .unwrap(),
            TrackingIssueAction::Created
        );
        assert_eq!(transport.issues.lock().unwrap().len(), 1);
        assert_eq!(
            upsert_tracking_issue_with(
                &transport,
                &target(),
                std::slice::from_ref(&first),
                "2026-10-30"
            )
            .unwrap(),
            TrackingIssueAction::Updated
        );
        assert_eq!(transport.issues.lock().unwrap().len(), 1);
        assert_eq!(
            upsert_tracking_issue_with(&transport, &target(), &[], "2026-10-31").unwrap(),
            TrackingIssueAction::Closed
        );
        assert_eq!(
            transport.issues.lock().unwrap()[0]["state"],
            json!("closed")
        );
        assert_eq!(
            upsert_tracking_issue_with(&transport, &target(), &[], "2026-11-01").unwrap(),
            TrackingIssueAction::None
        );
        assert_eq!(
            upsert_tracking_issue_with(&transport, &target(), &[first], "2026-11-02").unwrap(),
            TrackingIssueAction::Reopened
        );
        assert_eq!(transport.issues.lock().unwrap()[0]["state"], json!("open"));
        let posts = transport
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|(method, _, _)| method == "POST")
            .count();
        assert_eq!(posts, 1);
    }

    #[test]
    fn too_large_body_only_runs_the_lookup() {
        let transport = MockGitHub::new();
        let many: Vec<Finding> = (0..600)
            .map(|index| {
                finding(
                    &format!("r{index}:1"),
                    Severity::Medium,
                    &format!("Long finding {index} {}", "x".repeat(150)),
                    &format!("package-{index}.json"),
                    Some(1.0),
                    Some("2026-01-01"),
                    None,
                )
            })
            .collect();
        assert_eq!(
            upsert_tracking_issue_with(&transport, &target(), &many, "2026-10-29").unwrap(),
            TrackingIssueAction::TooLarge
        );
        let requests = transport.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].0, "GET");
    }
}
