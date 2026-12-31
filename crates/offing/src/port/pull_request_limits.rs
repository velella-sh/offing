//! Port of `src/pull-request-limits.ts`.

use crate::port::offing_error::{PortError, PortResult};
use chrono::{DateTime, Datelike, Timelike, Weekday};
use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

pub const WEEK_DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitError {
    pub key: String,
    pub expected: String,
}

impl LimitError {
    pub fn message(&self, file_path: &str) -> String {
        format!(
            "Invalid {} in {}: expected {}.",
            self.key, file_path, self.expected
        )
    }
}

fn start_time_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^(?:[01][0-9]|2[0-3]):[0-5][0-9]$").unwrap())
}

fn end_time_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^(?:(?:[01][0-9]|2[0-3]):[0-5][0-9]|24:00)$").unwrap())
}

fn offset_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^([+-])([0-9]{2}):([0-9]{2})$").unwrap())
}

fn zone_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    if let Ok(value) = std::env::var("TZDIR")
        && !value.is_empty()
    {
        dirs.push(value);
    }
    for dir in [
        "/usr/share/zoneinfo",
        "/usr/lib/zoneinfo",
        "/usr/share/lib/zoneinfo",
        "/var/db/timezone/zoneinfo",
    ] {
        dirs.push(dir.to_string());
    }
    dirs
}

fn find_zone_file(zone: &str) -> Option<Vec<u8>> {
    if zone.is_empty()
        || zone.starts_with('/')
        || zone.contains('\0')
        || zone
            .split('/')
            .any(|part| part == ".." || part == "." || part.is_empty())
    {
        return None;
    }
    for dir in zone_dirs() {
        let exact = std::path::Path::new(&dir).join(zone);
        if let Ok(bytes) = std::fs::read(&exact)
            && bytes.starts_with(b"TZif")
        {
            return Some(bytes);
        }
        // Node's Intl resolves zone names case-insensitively.
        let mut current = std::path::PathBuf::from(&dir);
        let mut found = true;
        for part in zone.split('/') {
            let Ok(entries) = std::fs::read_dir(&current) else {
                found = false;
                break;
            };
            let lower = part.to_lowercase();
            let Some(entry) = entries
                .flatten()
                .find(|entry| entry.file_name().to_string_lossy().to_lowercase() == lower)
            else {
                found = false;
                break;
            };
            current = entry.path();
        }
        if found
            && let Ok(bytes) = std::fs::read(&current)
            && bytes.starts_with(b"TZif")
        {
            return Some(bytes);
        }
    }
    None
}

fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn be_i64(bytes: &[u8], at: usize) -> Option<i64> {
    Some(i64::from_be_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

fn be_i32(bytes: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The UTC offset in seconds from a TZif file at an instant.
fn tzif_offset(bytes: &[u8], epoch_seconds: i64) -> Option<i64> {
    if bytes.get(0..4) != Some(b"TZif") {
        return None;
    }
    let version = bytes.get(4).copied().unwrap_or(0);
    let parse_header = |at: usize| -> Option<(usize, usize, usize, usize, usize)> {
        let gmtcnt = be_u32(bytes, at + 20)? as usize;
        let stdcnt = be_u32(bytes, at + 24)? as usize;
        let leapcnt = be_u32(bytes, at + 28)? as usize;
        let timecnt = be_u32(bytes, at + 32)? as usize;
        let typecnt = be_u32(bytes, at + 36)? as usize;
        let charcnt = be_u32(bytes, at + 40)? as usize;
        Some((timecnt, typecnt, charcnt, leapcnt, stdcnt + gmtcnt))
    };
    let (mut timecnt, mut typecnt, mut charcnt, leapcnt, stdutcnt) = parse_header(0)?;
    let mut offset = 44usize;
    let mut time_size = 4usize;
    if version == b'2' || version == b'3' || version == b'4' {
        let first_block_len =
            timecnt * 4 + timecnt + typecnt * 6 + charcnt + leapcnt * 8 + stdutcnt;
        let second = 44 + first_block_len;
        if bytes.get(second..second + 4) != Some(b"TZif") {
            return None;
        }
        let header = parse_header(second)?;
        timecnt = header.0;
        typecnt = header.1;
        charcnt = header.2;
        offset = second + 44;
        time_size = 8;
    }
    let transitions_at = offset;
    let indices_at = transitions_at + timecnt * time_size;
    let types_at = indices_at + timecnt;
    let types_end = types_at + typecnt * 6;
    let _ = charcnt;
    if types_end > bytes.len() {
        return None;
    }
    if typecnt == 0 {
        return None;
    }
    let mut chosen_type = 0usize;
    for index in 0..timecnt {
        let time = if time_size == 8 {
            be_i64(bytes, transitions_at + index * 8)?
        } else {
            i64::from(be_i32(bytes, transitions_at + index * 4)?)
        };
        if time <= epoch_seconds {
            chosen_type = *bytes.get(indices_at + index)? as usize;
        } else {
            break;
        }
    }
    if chosen_type >= typecnt {
        return None;
    }
    let gmtoff = be_i32(bytes, types_at + chosen_type * 6)?;
    Some(i64::from(gmtoff))
}

fn fixed_zone_offset(zone: &str) -> Option<i64> {
    let captures = offset_pattern().captures(zone)?;
    let sign = if captures.get(1)?.as_str() == "-" {
        -1
    } else {
        1
    };
    let hours: i64 = captures.get(2)?.as_str().parse().ok()?;
    let minutes: i64 = captures.get(3)?.as_str().parse().ok()?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(sign * (hours * 3600 + minutes * 60))
}

fn zone_offset(zone: &str, epoch_seconds: i64) -> Option<i64> {
    if let Some(offset) = fixed_zone_offset(zone) {
        return Some(offset);
    }
    let bytes = find_zone_file(zone)?;
    tzif_offset(&bytes, epoch_seconds)
}

pub fn known_zone(zone: &str) -> bool {
    if fixed_zone_offset(zone).is_some() {
        return true;
    }
    find_zone_file(zone).is_some()
}

fn weekday_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "mon",
        Weekday::Tue => "tue",
        Weekday::Wed => "wed",
        Weekday::Thu => "thu",
        Weekday::Fri => "fri",
        Weekday::Sat => "sat",
        Weekday::Sun => "sun",
    }
}

/// The weekday and `HH:MM` in a window's time zone at the given epoch milliseconds.
pub fn clock(window: &Value, now_ms: f64) -> Option<Map<String, Value>> {
    let zone = window
        .get("timezone")
        .and_then(Value::as_str)
        .unwrap_or("UTC");
    let epoch_seconds = (now_ms / 1000.0).floor() as i64;
    let offset = zone_offset(zone, epoch_seconds)?;
    let local = DateTime::from_timestamp(epoch_seconds + offset, 0)?.naive_utc();
    let day = weekday_name(local.weekday());
    let time = format!("{:02}:{:02}", local.hour(), local.minute());
    let mut result = Map::new();
    result.insert("day".into(), Value::String(day.into()));
    result.insert("time".into(), Value::String(time));
    Some(result)
}

/// Why `now` is outside the window, or `None` inside it.
pub fn window_refusal(window: Option<&Value>, now_ms: f64) -> Option<String> {
    let window = window?;
    let clock = clock(window, now_ms)?;
    let day = clock.get("day").and_then(Value::as_str).unwrap_or("");
    let time = clock.get("time").and_then(Value::as_str).unwrap_or("");
    let allowed = window
        .get("days")
        .and_then(Value::as_array)
        .map(|days| days.iter().any(|allowed| allowed.as_str() == Some(day)))
        .unwrap_or(true);
    let start = window
        .get("start")
        .and_then(Value::as_str)
        .unwrap_or("00:00");
    let end = window.get("end").and_then(Value::as_str).unwrap_or("24:00");
    let open = allowed && time >= start && time < end;
    if open {
        return None;
    }
    Some(format!(
        "it is {day} {time} {}, outside pullRequests.window.",
        window
            .get("timezone")
            .and_then(Value::as_str)
            .unwrap_or("UTC")
    ))
}

fn is_week_day(value: &Value) -> bool {
    value.as_str().is_some_and(|day| WEEK_DAYS.contains(&day))
}

fn own_branch(pull: &Value, repository: &str) -> Option<String> {
    let head = pull.as_object()?.get("head")?.as_object()?;
    let repo = head.get("repo")?.as_object()?;
    let ref_name = head.get("ref")?.as_str()?;
    (repo.get("full_name").and_then(Value::as_str) == Some(repository)
        && ref_name.starts_with("offing/"))
    .then(|| ref_name.to_string())
}

/// The head branches of the repository's own open `offing/` pull requests.
pub fn open_offing_branches<F>(repository: &str, mut list: F) -> PortResult<Vec<String>>
where
    F: FnMut(&str) -> PortResult<Value>,
{
    let mut branches = Vec::new();
    for page in 1..=10 {
        let path = format!("/repos/{repository}/pulls?state=open&per_page=100&page={page}");
        let batch = list(&path)?;
        let Some(items) = batch.as_array() else {
            return Err(PortError::plain(
                "GitHub did not list the open pull requests.",
            ));
        };
        for pull in items {
            if let Some(branch) = own_branch(pull, repository) {
                branches.push(branch);
            }
        }
        if items.len() < 100 {
            return Ok(branches);
        }
    }
    Err(PortError::plain(
        "Too many open pull requests to apply pullRequests.maxOpen.",
    ))
}

/// Why no pull request may be opened now, or `None` when one may.
pub fn opening_refusal<F>(
    limits: Option<&Value>,
    repository: &str,
    list: F,
    now_ms: f64,
) -> PortResult<Option<String>>
where
    F: FnMut(&str) -> PortResult<Value>,
{
    let closed = window_refusal(limits.and_then(|value| value.get("window")), now_ms);
    if closed.is_some() {
        return Ok(closed);
    }
    let Some(max_open) = limits
        .and_then(|value| value.get("maxOpen"))
        .and_then(Value::as_f64)
    else {
        return Ok(closed);
    };
    let open = open_offing_branches(repository, list)?.len();
    if (open as f64) < max_open {
        Ok(None)
    } else {
        Ok(Some(format!(
            "{open} Offing pull requests are open and pullRequests.maxOpen is {}.",
            crate::port::offing_error::js_number_to_string(max_open)
        )))
    }
}

fn limit_error(key: &str, expected: &str) -> LimitError {
    LimitError {
        key: key.into(),
        expected: expected.into(),
    }
}

fn check_object<'a>(
    value: &'a Value,
    keys: &[&str],
    at: &str,
) -> Result<&'a Map<String, Value>, LimitError> {
    let Some(object) = value.as_object() else {
        return Err(limit_error(at, "an object"));
    };
    if let Some(unknown) = object.keys().find(|key| !keys.contains(&key.as_str())) {
        return Err(limit_error(
            &format!("{at}.{unknown}"),
            &format!("only {}", keys.join(", ")),
        ));
    }
    Ok(object)
}

fn parse_time(
    value: Option<&Value>,
    pattern: &Regex,
    at: &str,
) -> Result<Option<String>, LimitError> {
    let Some(value) = value else {
        return Ok(None);
    };
    match value.as_str() {
        Some(text) if pattern.is_match(text) => Ok(Some(text.to_string())),
        _ => Err(limit_error(at, "a 24-hour HH:MM time")),
    }
}

fn parse_days(value: Option<&Value>) -> Result<Option<Vec<Value>>, LimitError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(days) = value.as_array() else {
        return Err(limit_error(
            "window.days",
            &format!("a list of {}", WEEK_DAYS.join(", ")),
        ));
    };
    if days.is_empty() || !days.iter().all(is_week_day) {
        return Err(limit_error(
            "window.days",
            &format!("a list of {}", WEEK_DAYS.join(", ")),
        ));
    }
    Ok(Some(days.clone()))
}

fn parse_timezone(value: Option<&Value>) -> Result<Option<String>, LimitError> {
    let Some(value) = value else {
        return Ok(None);
    };
    match value.as_str() {
        Some(zone) if known_zone(zone) => Ok(Some(zone.to_string())),
        _ => Err(limit_error(
            "window.timezone",
            "an IANA time zone such as Europe/Berlin",
        )),
    }
}

fn parse_window(value: &Value) -> Result<Value, LimitError> {
    let record = check_object(value, &["days", "start", "end", "timezone"], "window")?;
    let days = parse_days(record.get("days"))?;
    let start = parse_time(record.get("start"), start_time_pattern(), "window.start")?;
    let end = parse_time(record.get("end"), end_time_pattern(), "window.end")?;
    let timezone = parse_timezone(record.get("timezone"))?;
    let effective_start = start.as_deref().unwrap_or("00:00");
    let effective_end = end.as_deref().unwrap_or("24:00");
    if effective_start >= effective_end {
        return Err(limit_error("window.end", "a time after window.start"));
    }
    let mut result = Map::new();
    if let Some(days) = days {
        result.insert("days".into(), Value::Array(days));
    }
    if let Some(start) = start {
        result.insert("start".into(), Value::String(start));
    }
    if let Some(end) = end {
        result.insert("end".into(), Value::String(end));
    }
    if let Some(timezone) = timezone {
        result.insert("timezone".into(), Value::String(timezone));
    }
    Ok(Value::Object(result))
}

fn cap(value: &Value) -> Result<Value, LimitError> {
    let Some(number) = value.as_f64() else {
        return Err(limit_error("maxOpen", "a whole number of at least 1"));
    };
    if number.fract() != 0.0 || number < 1.0 {
        return Err(limit_error("maxOpen", "a whole number of at least 1"));
    }
    Ok(crate::port::offing_error::js_number_value(number))
}

fn grouping(value: &Value) -> Result<String, LimitError> {
    match value.as_str() {
        Some("all") => Ok("all".into()),
        Some("ecosystem") => Ok("ecosystem".into()),
        _ => Err(limit_error("groupBy", "all or ecosystem")),
    }
}

/// Validates the raw `pullRequests` value.
pub fn parse_pull_request_limits(value: &Value) -> Result<Value, LimitError> {
    let record = check_object(value, &["window", "maxOpen", "groupBy"], "pullRequests")?;
    let mut result = Map::new();
    if let Some(window) = record.get("window") {
        result.insert("window".into(), parse_window(window)?);
    }
    if let Some(max_open) = record.get("maxOpen") {
        result.insert("maxOpen".into(), cap(max_open)?);
    }
    if let Some(group_by) = record.get("groupBy") {
        result.insert("groupBy".into(), Value::String(grouping(group_by)?));
    }
    Ok(Value::Object(result))
}
