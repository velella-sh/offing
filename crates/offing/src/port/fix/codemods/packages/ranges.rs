//! Port of `src/fix/codemods/packages/ranges.ts`.

use std::sync::LazyLock;

use regex::Regex;
use velella_ebb::vers::{VersConstraint, VersRange, parse_vers};

use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::special_support::{JS_SPACE_INNER, js_space_pattern};
use crate::port::fix::codemods::packages::ebb_error;
use crate::port::required::CoreResult;

fn successor_range(range: &VersRange, join: &str) -> Option<String> {
    let first = range.constraints.first()?;
    if range.constraints.len() > 1 && range.constraints.len() - 1 > 0 && range.constraints.len() > 2
    {
        return None;
    }
    if range.constraints.len() > 2 {
        return None;
    }
    if let Some(second) = range.constraints.get(1)
        && (!comparator_starts(first, ">") || !comparator_starts(second, "<"))
    {
        return None;
    }
    Some(
        range
            .constraints
            .iter()
            .map(|constraint| {
                if constraint.comparator == velella_ebb::vers::Comparator::Equal {
                    constraint.version.clone()
                } else {
                    format!("{}{}", constraint.comparator.as_str(), constraint.version)
                }
            })
            .collect::<Vec<_>>()
            .join(join),
    )
}

fn comparator_starts(constraint: &VersConstraint, prefix: &str) -> bool {
    constraint.comparator.as_str().starts_with(prefix)
}

/// Translate only ranges that can retain the declaration's npm style without selecting a release.
pub fn npm_range(original: &str, vers: &str) -> CoreResult<Option<String>> {
    let range = parse_vers(vers).map_err(ebb_error)?;
    if !["npm", "semver"].contains(&range.scheme.as_str())
        || semver_shim::valid_range(original).is_none()
    {
        return Ok(None);
    }
    let Some(target) = successor_range(&range, " ") else {
        return Ok(None);
    };
    if semver_shim::valid_range(&target).is_none() {
        return Ok(None);
    }
    if semver_shim::valid(original).is_some() {
        let Some(version) = semver_shim::valid(&target) else {
            return Ok(None);
        };
        return Ok(Some(format!(
            "{}{version}",
            if original.starts_with('v') { "v" } else { "" }
        )));
    }
    let style = original
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default();
    if LATEST_RANGE.is_match(original) {
        return Ok(prefixed_range(&target, &style));
    }
    if original.starts_with(['<', '>'])
        && !original.contains("||")
        && target.starts_with(['<', '>'])
    {
        return Ok(Some(target));
    }
    Ok(None)
}

static LATEST_RANGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[~^][0-9]+(?:\.[0-9]+){0,2}$").unwrap());
static BOUNDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^>=([0-9]+\.[0-9]+\.[0-9]+) <([0-9]+\.[0-9]+\.[0-9]+)$").unwrap()
});
static PYTHON_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:[0-9]+![0-9]+|[0-9]+)(?:\.[0-9]+)*(?:(?:a|b|rc|\.post|\.dev)[0-9]+)*(?:\+[a-z0-9]+(?:[._-][a-z0-9]+)*)?$",
    )
    .unwrap()
});
static CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^(==|>=|<=|>|<)([ \t]*)([^{}]+)$",
        JS_SPACE_INNER
    ))
    .unwrap()
});
static SEPARATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r",{}*", js_space_pattern(r"\s"))).unwrap());

fn prefixed_range(target: &str, style: &str) -> Option<String> {
    if target.starts_with(style) && !style.is_empty() {
        return Some(target.to_owned());
    }
    let bounds = BOUNDS.captures(target)?;
    let candidate = format!("{style}{}", bounds.get(1)?.as_str());
    (semver_shim::valid_range(&candidate) == Some(format!("{target}-0"))).then_some(candidate)
}

/// Exact pins stay exact. Comparator ranges retain their operators and spacing between clauses.
pub fn python_range(original: &str, vers: &str, poetry: bool) -> CoreResult<Option<String>> {
    let range = parse_vers(vers).map_err(ebb_error)?;
    if range.scheme != "pypi"
        || !range
            .constraints
            .iter()
            .all(|constraint| PYTHON_VERSION.is_match(&constraint.version))
    {
        return Ok(None);
    }
    let Some(target) = successor_range(&range, ",") else {
        return Ok(None);
    };
    let exact = range.constraints.len() == 1
        && range.constraints[0].comparator == velella_ebb::vers::Comparator::Equal;
    if poetry && PYTHON_VERSION.is_match(original) {
        return Ok(exact.then_some(target));
    }
    let clauses = split_clauses(original);
    let versions: Vec<String> = clauses
        .iter()
        .enumerate()
        .filter(|(index, _)| index % 2 == 0)
        .map(|(_, value)| value.clone())
        .collect();
    if versions.len() != range.constraints.len() {
        return Ok(None);
    }
    let Some(formatted) = format_python_clauses(&versions, &range) else {
        return Ok(None);
    };
    let mut result = String::new();
    for (index, clause) in clauses.iter().enumerate() {
        if index % 2 == 0 {
            result.push_str(formatted.get(index / 2).unwrap_or(clause));
        } else {
            result.push_str(clause);
        }
    }
    Ok(Some(result))
}

fn split_clauses(original: &str) -> Vec<String> {
    let mut clauses = Vec::new();
    let mut last = 0usize;
    for matched in SEPARATOR.find_iter(original) {
        clauses.push(original[last..matched.start()].to_owned());
        clauses.push(matched.as_str().to_owned());
        last = matched.end();
    }
    clauses.push(original[last..].to_owned());
    clauses
}

fn format_python_clauses(versions: &[String], range: &VersRange) -> Option<Vec<String>> {
    let mut formatted = Vec::new();
    for (index, raw) in versions.iter().enumerate() {
        let clause = CLAUSE.captures(raw)?;
        let version = clause.get(3)?.as_str();
        let target = range.constraints.get(index)?;
        if !PYTHON_VERSION.is_match(version) {
            return None;
        }
        let written = clause.get(1)?.as_str();
        let expected = if target.comparator == velella_ebb::vers::Comparator::Equal {
            "=="
        } else {
            target.comparator.as_str()
        };
        if written != expected {
            return None;
        }
        formatted.push(format!(
            "{}{}{}",
            written,
            clause.get(2)?.as_str(),
            target.version
        ));
    }
    Some(formatted)
}
