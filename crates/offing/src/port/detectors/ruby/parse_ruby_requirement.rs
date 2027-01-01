//! Port of `src/detectors/ruby/parse-ruby-requirement.ts`.

use super::parse_ruby_runtime::js_trim;
use regex::Regex;
use std::sync::LazyLock;

pub static RUBY_REQUIREMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(~>|>=|<=|!=|=|>|<)?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*([0-9]+)(?:\.([0-9]+))?(?:\.([0-9]+))?(?:\.[0-9]+)*$",
    )
    .expect("ruby requirement")
});

type Version = [f64; 3];

const CEILING: Version = [99.0, 0.0, 0.0];
const FLOOR: Version = [0.0, 0.0, 0.0];

fn compare(left: Version, right: Version) -> i32 {
    for index in 0..3 {
        if left[index] != right[index] {
            return if left[index] < right[index] { -1 } else { 1 };
        }
    }
    0
}

enum Clause {
    Unreadable,
    Ignore,
    Range { lo: Version, hi: Version },
}

fn parse_number(text: &str) -> f64 {
    text.parse::<f64>().unwrap_or(0.0)
}

fn operator_range(
    operator: &str,
    lo: Version,
    next: Version,
    exact: Version,
    pessimistic: Version,
) -> Clause {
    match operator {
        "~>" => Clause::Range {
            lo,
            hi: pessimistic,
        },
        ">=" => Clause::Range { lo, hi: CEILING },
        ">" => Clause::Range {
            lo: next,
            hi: CEILING,
        },
        "<" => Clause::Range { lo: FLOOR, hi: lo },
        "<=" => Clause::Range {
            lo: FLOOR,
            hi: exact,
        },
        "!=" => Clause::Ignore,
        _ => Clause::Range { lo, hi: exact },
    }
}

fn clause_range(clause: &str) -> Clause {
    let Some(captures) = RUBY_REQUIREMENT.captures(js_trim(clause)) else {
        return Clause::Unreadable;
    };
    let operator = captures.get(1).map(|m| m.as_str()).unwrap_or("=");
    let major = parse_number(captures.get(2).map(|m| m.as_str()).unwrap_or(""));
    let minor = captures.get(3).map(|m| parse_number(m.as_str()));
    let patch = captures.get(4).map(|m| parse_number(m.as_str()));
    let lo = [major, minor.unwrap_or(0.0), patch.unwrap_or(0.0)];
    let next = match patch {
        Some(patch) => [major, lo[1], patch + 1.0],
        None => [major, minor.unwrap_or(-1.0) + 1.0, 0.0],
    };
    let exact = match minor {
        Some(_) => next,
        None => [major + 1.0, 0.0, 0.0],
    };
    let pessimistic = match patch {
        Some(_) => [major, lo[1] + 1.0, 0.0],
        None => [major + 1.0, 0.0, 0.0],
    };
    operator_range(operator, lo, next, exact, pessimistic)
}

pub fn allowed_ruby_lines(requirements: &[String]) -> Option<Vec<String>> {
    let mut lo = FLOOR;
    let mut hi = CEILING;
    for requirement in requirements {
        match clause_range(requirement) {
            Clause::Unreadable => return None,
            Clause::Ignore => continue,
            Clause::Range {
                lo: range_lo,
                hi: range_hi,
            } => {
                if compare(range_lo, lo) > 0 {
                    lo = range_lo;
                }
                if compare(range_hi, hi) < 0 {
                    hi = range_hi;
                }
            }
        }
    }
    if compare(hi, CEILING) == 0 {
        return None;
    }
    let mut lines = Vec::new();
    for minor in 0..=7 {
        let pair = [2.0, minor as f64];
        if compare(lo, [pair[0], pair[1] + 1.0, 0.0]) < 0
            && compare([pair[0], pair[1], 0.0], hi) < 0
        {
            lines.push(format!("{}.{}", pair[0] as i64, pair[1] as i64));
        }
    }
    for minor in 0..=4 {
        let pair = [3.0, minor as f64];
        if compare(lo, [pair[0], pair[1] + 1.0, 0.0]) < 0
            && compare([pair[0], pair[1], 0.0], hi) < 0
        {
            lines.push(format!("{}.{}", pair[0] as i64, pair[1] as i64));
        }
    }
    if lines.is_empty() { None } else { Some(lines) }
}
