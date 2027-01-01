//! Port of `src/detectors/dart/parse-dart-constraint.ts`.

use crate::port::detectors::special_support::{js_space_pattern, js_trim};
use crate::port::required::CoreResult;
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

type Version = [f64; 3];

const KNOWN_LINES: [(u32, u32); 22] = [
    (2, 12),
    (2, 13),
    (2, 14),
    (2, 15),
    (2, 16),
    (2, 17),
    (2, 18),
    (2, 19),
    (3, 0),
    (3, 1),
    (3, 2),
    (3, 3),
    (3, 4),
    (3, 5),
    (3, 6),
    (3, 7),
    (3, 8),
    (3, 9),
    (3, 10),
    (3, 11),
    (3, 12),
    (3, 13),
];

const CEILING: Version = [99.0, 0.0, 0.0];
const FLOOR: Version = [0.0, 0.0, 0.0];

static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(\^|~>?|>=|<=|==|!=|=|>|<)?v?([0-9]+)(?:\.([0-9]+|[*x]))?(?:\.([0-9]+|[*x]))?(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$",
    )
    .expect("dart token")
});
static COMMAS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"\s*,\s*")).expect("commas"));
static OP_SPACE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r"\s*(>=|<=|==|!=|~>|[<>=^~])\s+")).expect("operator space")
});
static WS_SPLIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"\s+")).expect("whitespace split"));
static ALTERNATIVES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&js_space_pattern(r"\s*\|\|?\s*")).expect("alternatives"));

fn compare(left: Version, right: Version) -> f64 {
    if left[0] != right[0] {
        left[0] - right[0]
    } else if left[1] != right[1] {
        left[1] - right[1]
    } else {
        left[2] - right[2]
    }
}

#[derive(Clone, Copy)]
struct Range {
    lo: Version,
    hi: Version,
}

enum ClauseRange {
    Unreadable,
    Unnarrowing,
    Range(Range),
}

fn wild(text: Option<&str>) -> bool {
    matches!(text, Some("*" | "x"))
}

fn clause_range(clause: &str) -> ClauseRange {
    let Some(found) = TOKEN.captures(clause) else {
        return if clause == "*" || clause == "any" {
            ClauseRange::Unnarrowing
        } else {
            ClauseRange::Unreadable
        };
    };
    let operator = found.get(1).map_or("", |m| m.as_str());
    let major: f64 = found
        .get(2)
        .and_then(|m| m.as_str().parse().ok())
        .unwrap_or(0.0);
    let minor = found
        .get(3)
        .filter(|m| !wild(Some(m.as_str())))
        .and_then(|m| m.as_str().parse::<f64>().ok());
    let patch = found
        .get(4)
        .filter(|m| !wild(Some(m.as_str())))
        .and_then(|m| m.as_str().parse::<f64>().ok());
    let lo = [major, minor.unwrap_or(0.0), patch.unwrap_or(0.0)];
    let next = if minor.is_none() {
        [major + 1.0, 0.0, 0.0]
    } else if patch.is_none() {
        [major, minor.unwrap_or(0.0) + 1.0, 0.0]
    } else {
        [major, minor.unwrap_or(0.0), patch.unwrap_or(0.0) + 1.0]
    };
    let tilde = if minor.is_none() || patch.is_none() {
        [major + 1.0, 0.0, 0.0]
    } else {
        [major, minor.unwrap_or(0.0) + 1.0, 0.0]
    };
    let caret = [major + 1.0, 0.0, 0.0];
    match operator {
        "^" => ClauseRange::Range(Range { lo, hi: caret }),
        "~" | "~>" => ClauseRange::Range(Range { lo, hi: tilde }),
        ">=" => ClauseRange::Range(Range { lo, hi: CEILING }),
        ">" => ClauseRange::Range(Range {
            lo: next,
            hi: CEILING,
        }),
        "<" => ClauseRange::Range(Range { lo: FLOOR, hi: lo }),
        "<=" => ClauseRange::Range(Range {
            lo: FLOOR,
            hi: next,
        }),
        "!=" => ClauseRange::Unnarrowing,
        _ => ClauseRange::Range(Range { lo, hi: next }),
    }
}

fn group_range(group: &str) -> Option<Range> {
    let joined = OP_SPACE.replace_all(group, "$1");
    let joined = COMMAS.replace_all(&joined, " ");
    let trimmed = js_trim(&joined);
    if trimmed.is_empty() {
        return None;
    }
    let mut lo = FLOOR;
    let mut hi = CEILING;
    for clause in WS_SPLIT.split(trimmed) {
        match clause_range(clause) {
            ClauseRange::Unreadable => return None,
            ClauseRange::Unnarrowing => continue,
            ClauseRange::Range(range) => {
                if compare(range.lo, lo) > 0.0 {
                    lo = range.lo;
                }
                if compare(range.hi, hi) < 0.0 {
                    hi = range.hi;
                }
            }
        }
    }
    Some(Range { lo, hi })
}

fn lines_in(range: Range) -> Vec<String> {
    KNOWN_LINES
        .iter()
        .filter(|(major, minor)| {
            let start = [f64::from(*major), f64::from(*minor), 0.0];
            let end = [f64::from(*major), f64::from(*minor) + 1.0, 0.0];
            compare(range.lo, end) < 0.0 && compare(start, range.hi) < 0.0
        })
        .map(|(major, minor)| format!("{major}.{minor}"))
        .collect()
}

pub fn allowed_dart_lines(constraint: &str) -> CoreResult<Option<Vec<String>>> {
    if constraint.encode_utf16().count() > 256
        || constraint.contains("${")
        || constraint.contains('`')
    {
        return Ok(None);
    }
    let alternatives: Vec<&str> = ALTERNATIVES.split(constraint).collect();
    let mut lines: BTreeSet<(u32, u32)> = BTreeSet::new();
    for alternative in alternatives {
        let Some(range) = group_range(alternative) else {
            return Ok(None);
        };
        if compare(range.hi, CEILING) == 0.0 {
            return Ok(None);
        }
        for line in lines_in(range) {
            if let Some((major, minor)) = line.split_once('.')
                && let (Ok(major), Ok(minor)) = (major.parse(), minor.parse())
            {
                lines.insert((major, minor));
            }
        }
    }
    if lines.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        lines
            .into_iter()
            .map(|(major, minor)| format!("{major}.{minor}"))
            .collect(),
    ))
}
