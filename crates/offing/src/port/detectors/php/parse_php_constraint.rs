//! Port of `src/detectors/php/parse-php-constraint.ts`.

use crate::port::required::CoreResult;
use regex::Regex;
use std::sync::LazyLock;

type Version = [f64; 3];

const CEILING: Version = [99.0, 0.0, 0.0];
const FLOOR: Version = [0.0, 0.0, 0.0];
const KNOWN_LINES: [(f64, f64); 11] = [
    (7.0, 0.0),
    (7.0, 1.0),
    (7.0, 2.0),
    (7.0, 3.0),
    (7.0, 4.0),
    (8.0, 0.0),
    (8.0, 1.0),
    (8.0, 2.0),
    (8.0, 3.0),
    (8.0, 4.0),
    (8.0, 5.0),
];
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\^|~>?|>=|<=|==|!=|=|>|<)?v?([0-9]+)(?:\.([0-9]+|[x*]))?(?:\.([0-9]+|[x*]))?(?:-?[A-Za-z][A-Za-z0-9_.-]*)?$")
        .expect("token")
});
static UNREADABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[^A-Za-z0-9_])as(?:$|[^A-Za-z0-9_])|dev-|@dev").expect("unreadable")
});
static ALTERNATIVE_SPLIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\|\|?\s*").expect("split"));
static SPACED_OPERATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*(>=|<=|==|!=|~>|[<>=^~])\s+").expect("spaced op"));
static COMMA_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*,\s*").expect("comma"));
static HYPHEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\S+)\s+-\s+(\S+)$").expect("hyphen"));
static UPPER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+)(?:\.([0-9]+))?$").expect("upper"));

#[derive(Clone, Copy)]
struct Range {
    lo: Version,
    hi: Version,
}

fn compare(left: Version, right: Version) -> f64 {
    for index in 0..3 {
        let difference = left[index] - right[index];
        if difference != 0.0 {
            return difference;
        }
    }
    0.0
}

fn wild(text: Option<&str>) -> bool {
    matches!(text, Some("*" | "x"))
}

fn clause_range(clause: &str) -> Option<Option<Range>> {
    let Some(found) = TOKEN.captures(clause) else {
        return if clause == "*" { Some(None) } else { None };
    };
    let operator = found.get(1).map(|m| m.as_str()).unwrap_or("");
    let major_text = found.get(2).map(|m| m.as_str()).unwrap_or("0");
    let major: f64 = major_text.parse().unwrap_or(f64::NAN);
    let minor_text = found.get(3).map(|m| m.as_str());
    let patch_text = found.get(4).map(|m| m.as_str());
    let minor = match minor_text {
        Some(text) if !wild(Some(text)) => Some(text.parse::<f64>().unwrap_or(f64::NAN)),
        _ => None,
    };
    let patch = match patch_text {
        Some(text) if !wild(Some(text)) => Some(text.parse::<f64>().unwrap_or(f64::NAN)),
        _ => None,
    };
    let lo = [major, minor.unwrap_or(0.0), patch.unwrap_or(0.0)];
    let next = match (minor, patch) {
        (None, _) => [major + 1.0, 0.0, 0.0],
        (Some(minor), None) => [major, minor + 1.0, 0.0],
        (Some(minor), Some(patch)) => [major, minor, patch + 1.0],
    };
    let tilde = match (minor, patch) {
        (Some(minor), Some(_)) => [major, minor + 1.0, 0.0],
        _ => [major + 1.0, 0.0, 0.0],
    };
    let caret = [major + 1.0, 0.0, 0.0];
    let range = match operator {
        "^" => Some(Range { lo, hi: caret }),
        "~" | "~>" => Some(Range { lo, hi: tilde }),
        ">=" => Some(Range { lo, hi: CEILING }),
        ">" => Some(Range {
            lo: next,
            hi: CEILING,
        }),
        "<" => Some(Range { lo: FLOOR, hi: lo }),
        "<=" => Some(Range {
            lo: FLOOR,
            hi: next,
        }),
        "!=" => None,
        _ => Some(Range { lo, hi: next }),
    };
    Some(range)
}

fn expand_hyphen(group: &str) -> String {
    let Some(found) = HYPHEN.captures(group.trim()) else {
        return group.to_owned();
    };
    let lower = found.get(1).map(|m| m.as_str()).unwrap_or("");
    let upper_text = found.get(2).map(|m| m.as_str()).unwrap_or("");
    if let Some(upper) = UPPER.captures(upper_text) {
        let major = upper.get(1).map(|m| m.as_str()).unwrap_or("");
        if let Some(minor) = upper.get(2).map(|m| m.as_str()) {
            let minor_number: f64 = minor.parse().unwrap_or(0.0);
            return format!(">={lower} <{major}.{}.0", (minor_number + 1.0) as i64);
        }
        let major_number: f64 = major.parse().unwrap_or(0.0);
        return format!(">={lower} <{}.0.0", (major_number + 1.0) as i64);
    }
    format!(">={lower} <={upper_text}")
}

fn group_range(group: &str) -> Option<Range> {
    let normalized = SPACED_OPERATOR.replace_all(group, "$1");
    let normalized = COMMA_SPACE.replace_all(&normalized, " ");
    let trimmed = normalized.trim();
    let clauses: Vec<&str> = trimmed.split_whitespace().collect();
    let clauses: Vec<&str> = if clauses.is_empty() {
        vec![""]
    } else {
        clauses
    };
    let mut lo = FLOOR;
    let mut hi = CEILING;
    for clause in clauses {
        let range = clause_range(clause)?;
        let Some(range) = range else {
            continue;
        };
        if compare(range.lo, lo) > 0.0 {
            lo = range.lo;
        }
        if compare(range.hi, hi) < 0.0 {
            hi = range.hi;
        }
    }
    Some(Range { lo, hi })
}

fn lines_in(range: Range) -> Vec<String> {
    KNOWN_LINES
        .iter()
        .filter(|(major, minor)| {
            let start = [*major, *minor, 0.0];
            let end = [*major, *minor + 1.0, 0.0];
            compare(range.lo, end) < 0.0 && compare(start, range.hi) < 0.0
        })
        .map(|(major, minor)| format!("{}.{}", *major as i64, *minor as i64))
        .collect()
}

pub fn allowed_php_lines(constraint: &str) -> CoreResult<Option<Vec<String>>> {
    if constraint.encode_utf16().count() > 256 || UNREADABLE.is_match(constraint) {
        return Ok(None);
    }
    let mut lines = std::collections::BTreeSet::new();
    for alternative in ALTERNATIVE_SPLIT.split(constraint) {
        let expanded = expand_hyphen(alternative);
        let Some(range) = group_range(&expanded) else {
            return Ok(None);
        };
        if compare(range.hi, CEILING) == 0.0 {
            return Ok(None);
        }
        for line in lines_in(range) {
            lines.insert(line);
        }
    }
    if lines.is_empty() {
        return Ok(None);
    }
    let mut result: Vec<String> = lines.into_iter().collect();
    result.sort_by(|left, right| {
        let left: f64 = left.parse().unwrap_or(0.0);
        let right: f64 = right.parse().unwrap_or(0.0);
        left.partial_cmp(&right)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(Some(result))
}
