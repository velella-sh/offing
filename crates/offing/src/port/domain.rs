//! Port of `src/domain.ts`.

use crate::port::offing_error::{PortResult, js_number_to_string};
use crate::types::{RiskInputs, RiskScore, RiskScorePoints};
use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

pub const RISK_SCORE_CAPS: (f64, f64, f64) = (50.0, 25.0, 25.0);
const DAY_MS: f64 = 86_400_000.0;

fn iso_date_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$").unwrap())
}

/// Milliseconds for `YYYY-MM-DDT00:00:00Z` with JavaScript's rollover of an out-of-range day.
fn parse_day_ms(date: &str) -> Option<f64> {
    if !iso_date_pattern().is_match(date) {
        return None;
    }
    let year: i32 = date[0..4].parse().ok()?;
    let month: i32 = date[5..7].parse().ok()?;
    let day: i32 = date[8..10].parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // JavaScript accepts 2026-02-30 and rolls it into March; chrono rejects it, so compute the day offset.
    let year = i64::from(year);
    let previous = year - 1;
    let days_before_year = 365 * year
        + (previous.div_euclid(4) - previous.div_euclid(100) + previous.div_euclid(400) + 1);
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let lengths = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let month_index = (month - 1) as usize;
    let days_before_month: i64 = lengths
        .iter()
        .take(month_index)
        .map(|value| i64::from(*value))
        .sum();
    // 0000-01-01 is 719528 days before 1970-01-01 in the proleptic Gregorian calendar.
    let days_from_epoch = (days_before_year - 719_528) + days_before_month + i64::from(day - 1);
    Some(days_from_epoch as f64 * DAY_MS)
}

/// Scores how urgent a finding is from its deadline, usages and imported advisories.
pub fn risk_score(finding: &Value, today: &str, advisories: Option<f64>) -> PortResult<RiskScore> {
    let today_ms = parse_day_ms(today);
    let Some(today_ms) = today_ms else {
        return Err(crate::port::offing_error::PortError::plain(format!(
            "\"{today}\" is not a date (YYYY-MM-DD)."
        )));
    };
    let deadline = finding.get("deadline").and_then(Value::as_str);
    let deadline_ms = deadline.and_then(parse_day_ms);
    let days_past_end_of_life = deadline_ms
        .map(|deadline| ((today_ms - deadline) / DAY_MS).floor().max(0.0))
        .unwrap_or(0.0);
    let usage_count = finding
        .get("impact")
        .and_then(|impact| impact.get("usageCount"))
        .and_then(Value::as_f64)
        .or_else(|| {
            finding
                .get("usages")
                .and_then(Value::as_array)
                .map(|usages| usages.len() as f64)
        })
        .unwrap_or(0.0);
    let advisories_input = advisories.unwrap_or(0.0);
    let inputs = RiskInputs {
        days_past_end_of_life,
        usage_count,
        advisories: advisories_input.floor().max(0.0),
    };
    let points = RiskScorePoints {
        end_of_life: ((days_past_end_of_life * RISK_SCORE_CAPS.0) / 730.0)
            .floor()
            .min(RISK_SCORE_CAPS.0),
        usage: (usage_count * 5.0).min(RISK_SCORE_CAPS.1),
        advisories: (inputs.advisories * 5.0).min(RISK_SCORE_CAPS.2),
    };
    Ok(RiskScore {
        score: points.end_of_life + points.usage + points.advisories,
        inputs,
        points,
    })
}

fn yaml_extension(path: &str) -> bool {
    path.ends_with(".yml") || path.ends_with(".yaml")
}

/// True when a dependency or action pulls the finding in; a chain of local CI files still ends at a declared line.
pub fn is_pulled_in(dependency_path: Option<&[String]>) -> bool {
    let Some(path) = dependency_path else {
        return false;
    };
    let start = path.first().map(String::as_str).unwrap_or("");
    let calls = path.get(1..).unwrap_or(&[]);
    !yaml_extension(start)
        || !calls
            .iter()
            .all(|call| call.starts_with("./") || call.starts_with("$/"))
}

/// A helper used by reports/tests that need JavaScript's number-to-string form.
pub fn number_text(value: f64) -> String {
    js_number_to_string(value)
}
