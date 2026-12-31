//! Port of `src/pull-request-limits.ts`.

use crate::port::offing_error::{
    PortError, PortResult, js_lossy_text, js_non_finite_text, js_number_to_string,
};
use chrono::{DateTime, Datelike, NaiveDate, Timelike, Weekday};
use flate2::read::GzDecoder;
use regex::Regex;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::sync::OnceLock;

pub const WEEK_DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitError {
    pub key: String,
    pub expected: String,
}

impl LimitError {
    pub fn message(&self, file_path: &str) -> String {
        js_lossy_text(&format!(
            "Invalid {} in {}: expected {}.",
            self.key, file_path, self.expected
        ))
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

// Bundled IANA tzdata 2026e (the release bundled by the Node 24.24.0 / ICU 78.3 oracle), compiled
// with `zic -d out africa antarctica asia australasia europe northamerica southamerica etcetera
// factory backward`, excluding Factory, packed as OFFZ entries and gzip-compressed. This avoids
// host zoneinfo dependence and matches the Node 24 oracle without per-zone overrides.
const TZDATA_GZ: &[u8] = include_bytes!("tzdata.bin.gz");

struct EmbeddedZones {
    payload: Vec<u8>,
    index: BTreeMap<String, (usize, usize)>,
}

impl EmbeddedZones {
    fn get(&self, name: &str) -> Option<Vec<u8>> {
        let (start, end) = *self.index.get(&name.to_ascii_lowercase())?;
        self.payload.get(start..end).map(<[u8]>::to_vec)
    }
}

fn embedded_zones() -> &'static EmbeddedZones {
    static ZONES: OnceLock<EmbeddedZones> = OnceLock::new();
    ZONES.get_or_init(|| {
        let mut decoder = GzDecoder::new(TZDATA_GZ);
        let mut payload = Vec::new();
        let _ = decoder.read_to_end(&mut payload);
        let mut index = BTreeMap::new();
        if payload.len() >= 9 && payload.starts_with(b"OFFZ") && payload[4] == 1 {
            let count =
                u32::from_be_bytes([payload[5], payload[6], payload[7], payload[8]]) as usize;
            let mut at = 9usize;
            for _ in 0..count {
                let Some(name_end) = at
                    .checked_add(2)
                    .and_then(|next| payload.get(at..next))
                    .map(|bytes| at + 2 + u16::from_be_bytes([bytes[0], bytes[1]]) as usize)
                else {
                    break;
                };
                if name_end > payload.len() {
                    break;
                }
                let name = String::from_utf8_lossy(&payload[at + 2..name_end]).to_ascii_lowercase();
                let Some(data_start) = name_end.checked_add(4).filter(|end| *end <= payload.len())
                else {
                    break;
                };
                let length = u32::from_be_bytes([
                    payload[name_end],
                    payload[name_end + 1],
                    payload[name_end + 2],
                    payload[name_end + 3],
                ]) as usize;
                let Some(data_end) = data_start
                    .checked_add(length)
                    .filter(|end| *end <= payload.len())
                else {
                    break;
                };
                index.insert(name, (data_start, data_end));
                at = data_end;
            }
        }
        EmbeddedZones { payload, index }
    })
}

fn canonical_zone_alias(lower: &str) -> Option<&'static str> {
    Some(match lower {
        "canada/east-saskatchewan" => "America/Regina",
        "us/pacific-new" => "America/Los_Angeles",
        _ => return None,
    })
}

/// ICU keeps the Unix System V compatibility names with their own fixed offsets and legacy US
/// daylight rules (last Sunday in April to October from 1902, with the 1974/1975 exceptions),
/// not the current tzdata backward zones.
fn systemv_legacy_offset(zone: &str) -> Option<(i64, i64)> {
    let lower = zone.to_ascii_lowercase();
    let (standard, daylight) = match lower.as_str() {
        "systemv/est5" => (-5 * 3600, -5 * 3600),
        "systemv/cst6" => (-6 * 3600, -6 * 3600),
        "systemv/mst7" => (-7 * 3600, -7 * 3600),
        "systemv/pst8" => (-8 * 3600, -8 * 3600),
        "systemv/ast4" => (-4 * 3600, -4 * 3600),
        "systemv/hst10" => (-10 * 3600, -10 * 3600),
        "systemv/yst9" => (-9 * 3600, -9 * 3600),
        "systemv/est5edt" => (-5 * 3600, -4 * 3600),
        "systemv/cst6cdt" => (-6 * 3600, -5 * 3600),
        "systemv/mst7mdt" => (-7 * 3600, -6 * 3600),
        "systemv/pst8pdt" => (-8 * 3600, -7 * 3600),
        "systemv/ast4adt" => (-4 * 3600, -3 * 3600),
        "systemv/yst9ydt" => (-9 * 3600, -8 * 3600),
        _ => return None,
    };
    Some((standard, daylight))
}

fn last_sunday(year: i32, month: u32) -> Option<NaiveDate> {
    let last_day = days_in_month(year, month);
    let mut date = NaiveDate::from_ymd_opt(year, month, last_day)?;
    while date.weekday() != Weekday::Sun {
        date = date.pred_opt()?;
    }
    Some(date)
}

fn first_sunday(year: i32, month: u32) -> Option<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let offset = (7 - first.weekday().num_days_from_sunday()) % 7;
    NaiveDate::from_ymd_opt(year, month, 1 + offset)
}

fn systemv_offset(zone: &str, epoch_seconds: i64) -> Option<i64> {
    let (standard, daylight) = systemv_legacy_offset(zone)?;
    if standard == daylight {
        return Some(standard);
    }
    let local = DateTime::from_timestamp(epoch_seconds.checked_add(standard)?, 0)?.year();
    if local < 1902 {
        return Some(standard);
    }
    let (start_day, end_day) = match local {
        1974 => (first_sunday(1974, 1)?, last_sunday(1974, 11)?),
        1975 => (last_sunday(1975, 2)?, last_sunday(1975, 10)?),
        _ => (last_sunday(local, 4)?, last_sunday(local, 10)?),
    };
    let start_local = start_day.and_hms_opt(2, 0, 0)?.and_utc().timestamp();
    let end_local = end_day.and_hms_opt(2, 0, 0)?.and_utc().timestamp();
    let start_utc = start_local.checked_sub(standard)?;
    let end_utc = end_local.checked_sub(daylight)?;
    Some(if epoch_seconds >= start_utc && epoch_seconds < end_utc {
        daylight
    } else {
        standard
    })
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
    let lower = zone.to_ascii_lowercase();
    if matches!(lower.as_str(), "factory" | "posixrules" | "localtime") {
        return None;
    }
    let name = canonical_zone_alias(&lower).unwrap_or(zone);
    embedded_zones().get(name)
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

struct TzifInfo<'a> {
    times: Vec<i64>,
    indices: &'a [u8],
    types: &'a [u8],
    typecnt: usize,
    footer: Option<&'a str>,
}

fn parse_tzif(bytes: &[u8]) -> Option<TzifInfo<'_>> {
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
    let (first_timecnt, first_typecnt, first_charcnt, first_leapcnt, first_stdutcnt) =
        parse_header(0)?;
    let (timecnt, typecnt, charcnt, leapcnt, stdutcnt, offset, time_size) =
        if matches!(version, b'2'..=b'4') {
            let first_block_len = first_timecnt * 4
                + first_timecnt
                + first_typecnt * 6
                + first_charcnt
                + first_leapcnt * 8
                + first_stdutcnt;
            let second = 44usize.checked_add(first_block_len)?;
            if bytes.get(second..second + 4) != Some(b"TZif") {
                return None;
            }
            let (timecnt, typecnt, charcnt, leapcnt, stdutcnt) = parse_header(second)?;
            (
                timecnt,
                typecnt,
                charcnt,
                leapcnt,
                stdutcnt,
                second + 44,
                8usize,
            )
        } else {
            (
                first_timecnt,
                first_typecnt,
                first_charcnt,
                first_leapcnt,
                first_stdutcnt,
                44usize,
                4usize,
            )
        };
    if typecnt == 0 {
        return None;
    }
    let transitions_at = offset;
    let indices_at = transitions_at.checked_add(timecnt * time_size)?;
    let types_at = indices_at.checked_add(timecnt)?;
    let types_end = types_at.checked_add(typecnt * 6)?;
    if types_end > bytes.len() {
        return None;
    }
    let mut times = Vec::with_capacity(timecnt);
    for index in 0..timecnt {
        let time = if time_size == 8 {
            be_i64(bytes, transitions_at + index * 8)?
        } else {
            i64::from(be_i32(bytes, transitions_at + index * 4)?)
        };
        times.push(time);
    }
    let indices = bytes.get(indices_at..indices_at + timecnt)?;
    let types = bytes.get(types_at..types_end)?;
    let footer = if time_size == 8 {
        let data_end = types_end
            .checked_add(charcnt)?
            .checked_add(leapcnt * 12)?
            .checked_add(stdutcnt)?;
        bytes.get(data_end..).and_then(|tail| {
            let tail = tail.strip_prefix(b"\n")?;
            let end = tail
                .iter()
                .position(|byte| *byte == b'\n')
                .unwrap_or(tail.len());
            std::str::from_utf8(&tail[..end]).ok()
        })
    } else {
        None
    };
    Some(TzifInfo {
        times,
        indices,
        types,
        typecnt,
        footer,
    })
}

struct PosixParser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> PosixParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.at += 1;
        Some(byte)
    }

    fn unsigned(&mut self) -> Option<i64> {
        let start = self.at;
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
        if self.at == start {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.at])
            .ok()?
            .parse()
            .ok()
    }

    fn signed_hms(&mut self) -> Option<i64> {
        let sign = match self.peek() {
            Some(b'-') => {
                self.bump();
                -1
            }
            Some(b'+') => {
                self.bump();
                1
            }
            _ => 1,
        };
        let hours = self.unsigned()?;
        let mut minutes = 0i64;
        let mut seconds = 0i64;
        if self.peek() == Some(b':') {
            self.bump();
            minutes = self.unsigned()?;
            if self.peek() == Some(b':') {
                self.bump();
                seconds = self.unsigned()?;
            }
        }
        if hours > 167 || minutes > 59 || seconds > 59 {
            return None;
        }
        Some(sign * (hours * 3600 + minutes * 60 + seconds))
    }

    fn name(&mut self) -> Option<()> {
        if self.peek() == Some(b'<') {
            self.bump();
            while let Some(byte) = self.bump() {
                if byte == b'>' {
                    return Some(());
                }
            }
            return None;
        }
        let start = self.at;
        while self.peek().is_some_and(|byte| byte.is_ascii_alphabetic()) {
            self.at += 1;
        }
        (self.at > start).then_some(())
    }

    fn rule(&mut self) -> Option<PosixRule> {
        let kind = match self.peek()? {
            b'M' => {
                self.bump();
                let month = self.unsigned()?;
                if self.bump() != Some(b'.') {
                    return None;
                }
                let week = self.unsigned()?;
                if self.bump() != Some(b'.') {
                    return None;
                }
                let day = self.unsigned()?;
                if !(1..=12).contains(&month) || !(1..=5).contains(&week) || !(0..=6).contains(&day)
                {
                    return None;
                }
                PosixRuleKind::Month {
                    month: month as u32,
                    week,
                    day,
                }
            }
            b'J' => {
                self.bump();
                let day = self.unsigned()?;
                if !(1..=365).contains(&day) {
                    return None;
                }
                PosixRuleKind::Julian(day)
            }
            byte if byte.is_ascii_digit() => {
                let day = self.unsigned()?;
                if !(0..=365).contains(&day) {
                    return None;
                }
                PosixRuleKind::Zero(day)
            }
            _ => return None,
        };
        let time = if self.peek() == Some(b'/') {
            self.bump();
            self.signed_hms()?
        } else {
            7200
        };
        Some(PosixRule { kind, time })
    }
}

enum PosixRuleKind {
    Month { month: u32, week: i64, day: i64 },
    Julian(i64),
    Zero(i64),
}

struct PosixRule {
    kind: PosixRuleKind,
    time: i64,
}

struct PosixZone {
    standard: i64,
    daylight: Option<(i64, PosixRule, PosixRule)>,
}

fn parse_posix_zone(text: &str) -> Option<PosixZone> {
    let mut parser = PosixParser {
        bytes: text.as_bytes(),
        at: 0,
    };
    parser.name()?;
    let standard = -parser.signed_hms()?;
    if parser.peek().is_none() {
        return Some(PosixZone {
            standard,
            daylight: None,
        });
    }
    parser.name()?;
    let daylight_offset = match parser.peek()? {
        b',' => standard + 3600,
        b'+' | b'-' | b'0'..=b'9' => -parser.signed_hms()?,
        _ => return None,
    };
    if parser.peek() != Some(b',') {
        return None;
    }
    parser.bump();
    let start = parser.rule()?;
    if parser.bump() != Some(b',') {
        return None;
    }
    let end = parser.rule()?;
    Some(PosixZone {
        standard,
        daylight: Some((daylight_offset, start, end)),
    })
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn rule_local_timestamp(year: i32, rule: &PosixRule) -> Option<i64> {
    let date = match rule.kind {
        PosixRuleKind::Month { month, week, day } => {
            let first = NaiveDate::from_ymd_opt(year, month, 1)?;
            let first_weekday = first.weekday().num_days_from_sunday() as i64;
            let mut date_day = 1 + (day - first_weekday + 7) % 7 + (week - 1) * 7;
            if week >= 5 {
                let last = i64::from(days_in_month(year, month));
                while date_day > last {
                    date_day -= 7;
                }
            }
            NaiveDate::from_ymd_opt(year, month, date_day as u32)?
        }
        PosixRuleKind::Julian(day) => {
            let ordinal = if is_leap_year(year) && day >= 60 {
                day + 1
            } else {
                day
            };
            NaiveDate::from_yo_opt(year, ordinal as u32)?
        }
        PosixRuleKind::Zero(day) => NaiveDate::from_yo_opt(year, (day + 1) as u32)?,
    };
    let midnight = date.and_hms_opt(0, 0, 0)?.and_utc().timestamp();
    midnight.checked_add(rule.time)
}

fn posix_offset(zone: &PosixZone, epoch_seconds: i64) -> Option<i64> {
    let Some((daylight, start, end)) = &zone.daylight else {
        return Some(zone.standard);
    };
    let year = DateTime::from_timestamp(epoch_seconds, 0)?.year();
    let mut transitions = Vec::with_capacity(6);
    for candidate_year in (year - 1)..=(year + 1) {
        let start_local = rule_local_timestamp(candidate_year, start)?;
        let end_local = rule_local_timestamp(candidate_year, end)?;
        let start_utc = start_local.checked_sub(zone.standard)?;
        let end_utc = end_local.checked_sub(*daylight)?;
        transitions.push((start_utc, true));
        transitions.push((end_utc, false));
    }
    transitions.sort_by_key(|(time, _)| *time);
    let mut in_daylight = false;
    for (time, value) in transitions {
        if time <= epoch_seconds {
            in_daylight = value;
        } else {
            break;
        }
    }
    Some(if in_daylight {
        *daylight
    } else {
        zone.standard
    })
}

/// The UTC offset in seconds from a TZif file at an instant.
fn tzif_offset(bytes: &[u8], epoch_seconds: i64) -> Option<i64> {
    let info = parse_tzif(bytes)?;
    let last_transition = info.times.last().copied();
    if let Some(footer) = info.footer
        && last_transition.is_none_or(|last| epoch_seconds > last)
        && let Some(parsed) = parse_posix_zone(footer)
        && let Some(offset) = posix_offset(&parsed, epoch_seconds)
    {
        return Some(offset);
    }
    let mut chosen_type = 0usize;
    for (index, time) in info.times.iter().enumerate() {
        if *time <= epoch_seconds {
            chosen_type = *info.indices.get(index)? as usize;
        } else {
            break;
        }
    }
    if chosen_type >= info.typecnt {
        return None;
    }
    let gmtoff = be_i32(info.types, chosen_type * 6)?;
    Some(i64::from(gmtoff))
}

fn parse_clock_digits(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn fixed_zone_offset(zone: &str) -> Option<i64> {
    let (sign, rest) = if let Some(rest) = zone.strip_prefix('+') {
        (1, rest)
    } else if let Some(rest) = zone.strip_prefix('-') {
        (-1, rest)
    } else {
        let rest = zone.strip_prefix('\u{2212}')?;
        (-1, rest)
    };
    let bytes = rest.as_bytes();
    if !bytes.is_ascii() {
        return None;
    }
    let (hours_text, minutes_text) = if bytes.len() == 2 {
        (rest, "0")
    } else if bytes.len() == 4 {
        (&rest[..2], &rest[2..])
    } else if bytes.len() == 5 && bytes[2] == b':' {
        (&rest[..2], &rest[3..])
    } else {
        return None;
    };
    let hours = parse_clock_digits(hours_text)?;
    let minutes = parse_clock_digits(minutes_text)?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(sign as i64 * (i64::from(hours) * 3600 + i64::from(minutes) * 60))
}

fn zone_offset(zone: &str, epoch_seconds: i64) -> Option<i64> {
    if let Some(offset) = fixed_zone_offset(zone) {
        return Some(offset);
    }
    if let Some(offset) = systemv_offset(zone, epoch_seconds) {
        return Some(offset);
    }
    let bytes = find_zone_file(zone)?;
    tzif_offset(&bytes, epoch_seconds)
}

pub fn known_zone(zone: &str) -> bool {
    if fixed_zone_offset(zone).is_some() {
        return true;
    }
    if systemv_legacy_offset(zone).is_some() {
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

fn js_type_error() -> PortError {
    PortError {
        name: "TypeError".into(),
        message: "Cannot convert object to primitive value".into(),
        code: None,
    }
}

enum JsPrimitive {
    String(String),
    Number(f64),
    Bool(bool),
    Null,
}

fn js_to_primitive(value: &Value) -> PortResult<JsPrimitive> {
    if let Some(label) = js_non_finite_text(value) {
        return Ok(JsPrimitive::Number(match label {
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            _ => f64::NAN,
        }));
    }
    match value {
        Value::String(text) => Ok(JsPrimitive::String(text.clone())),
        Value::Number(number) => Ok(JsPrimitive::Number(number.as_f64().unwrap_or(f64::NAN))),
        Value::Bool(value) => Ok(JsPrimitive::Bool(*value)),
        Value::Null => Ok(JsPrimitive::Null),
        Value::Array(items) => {
            let mut joined = String::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    joined.push(',');
                }
                if !item.is_null() {
                    joined.push_str(&js_to_string(item)?);
                }
            }
            Ok(JsPrimitive::String(joined))
        }
        Value::Object(object) => {
            if object.contains_key("toString") {
                return Err(js_type_error());
            }
            Ok(JsPrimitive::String("[object Object]".into()))
        }
    }
}

fn js_to_string(value: &Value) -> PortResult<String> {
    if let Some(label) = js_non_finite_text(value) {
        return Ok(label.to_string());
    }
    match js_to_primitive(value)? {
        JsPrimitive::String(text) => Ok(text),
        JsPrimitive::Number(number) => Ok(js_number_to_string(number)),
        JsPrimitive::Bool(value) => Ok(value.to_string()),
        JsPrimitive::Null => Ok("null".into()),
    }
}

fn timezone_error_label(value: &Value) -> String {
    if let Some(label) = js_non_finite_text(value) {
        return label.to_string();
    }
    match value {
        Value::String(text) => js_lossy_text(text),
        Value::Number(number) => number
            .as_f64()
            .map(js_number_to_string)
            .unwrap_or_else(|| number.to_string()),
        Value::Bool(value) => value.to_string(),
        Value::Array(_) => "[object Array]".into(),
        Value::Object(_) => "#<Object>".into(),
        Value::Null => "null".into(),
    }
}

fn window_timezone(window: &Value) -> PortResult<String> {
    match window.get("timezone").filter(|value| !value.is_null()) {
        None => Ok("UTC".to_string()),
        Some(value) => js_to_string(value),
    }
}

fn compare_time(time: &str, other: &str, greater_or_equal: bool) -> bool {
    let left: Vec<u16> = time.encode_utf16().collect();
    let right: Vec<u16> = other.encode_utf16().collect();
    if greater_or_equal {
        left >= right
    } else {
        left < right
    }
}

fn compare_time_with_value(time: &str, value: &Value, greater_or_equal: bool) -> PortResult<bool> {
    match js_to_primitive(value)? {
        JsPrimitive::String(text) => Ok(compare_time(time, &text, greater_or_equal)),
        JsPrimitive::Number(_) | JsPrimitive::Bool(_) | JsPrimitive::Null => Ok(false),
    }
}

/// The weekday and `HH:MM` in a window's time zone at the given epoch milliseconds.
pub fn clock(window: &Value, now_ms: f64) -> PortResult<Map<String, Value>> {
    let zone = window_timezone(window)?;
    let epoch_seconds = (now_ms / 1000.0).floor() as i64;
    let offset = zone_offset(&zone, epoch_seconds).ok_or_else(|| PortError {
        name: "RangeError".into(),
        message: js_lossy_text(&format!(
            "Invalid time zone specified: {}",
            window
                .get("timezone")
                .filter(|value| !value.is_null())
                .map(timezone_error_label)
                .unwrap_or_else(|| zone.clone())
        )),
        code: None,
    })?;
    let local = DateTime::from_timestamp(epoch_seconds + offset, 0)
        .ok_or_else(|| PortError {
            name: "RangeError".into(),
            message: js_lossy_text(&format!("Invalid time zone specified: {zone}")),
            code: None,
        })?
        .naive_utc();
    let day = weekday_name(local.weekday());
    let time = format!("{:02}:{:02}", local.hour(), local.minute());
    let mut result = Map::new();
    result.insert("day".into(), Value::String(day.into()));
    result.insert("time".into(), Value::String(time));
    Ok(result)
}

/// Why `now` is outside the window, or `None` inside it.
pub fn window_refusal(window: Option<&Value>, now_ms: f64) -> PortResult<Option<String>> {
    let Some(window) = window else {
        return Ok(None);
    };
    let clock = clock(window, now_ms)?;
    let day = clock.get("day").and_then(Value::as_str).unwrap_or("");
    let time = clock.get("time").and_then(Value::as_str).unwrap_or("");
    let allowed = match window.get("days").filter(|value| !value.is_null()) {
        None => true,
        Some(Value::Array(days)) => days.iter().any(|allowed| allowed.as_str() == Some(day)),
        Some(_) => {
            return Err(PortError {
                name: "TypeError".into(),
                message: "(window.days ?? weekDays).some is not a function".into(),
                code: None,
            });
        }
    };
    let start_ok = match window.get("start").filter(|value| !value.is_null()) {
        None => compare_time(time, "00:00", true),
        Some(start) => compare_time_with_value(time, start, true)?,
    };
    let end_ok = match window.get("end").filter(|value| !value.is_null()) {
        None => compare_time(time, "24:00", false),
        Some(end) => compare_time_with_value(time, end, false)?,
    };
    if allowed && start_ok && end_ok {
        return Ok(None);
    }
    let zone = window_timezone(window)?;
    Ok(Some(format!(
        "it is {day} {time} {zone}, outside pullRequests.window."
    )))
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
    let closed = window_refusal(limits.and_then(|value| value.get("window")), now_ms)?;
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
    let Some(object) = value
        .as_object()
        .filter(|_| crate::port::offing_error::js_non_finite_text(value).is_none())
    else {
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
