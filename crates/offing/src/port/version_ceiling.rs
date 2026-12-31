//! Port of `src/version-ceiling.ts`.

use std::cmp::Ordering;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};
use velella_ebb::validate::js::number;

use crate::port::required::{CoreResult, js_string, js_trim};

static CLAUSE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^((?:\^|~>|~|>=|<=|==|!=|=|>|<))?v?([0-9]+(?:\.(?:[0-9]+|[*x]))*)(?:-[A-Za-z0-9_.]+)?$",
    )
    .expect("clause regex")
});
static OPERATOR_SPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?P<op>\^|~>|~|>=|<=|==|!=|=|>|<)\s+").expect("operator regex"));
static LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r">=([0-9]+(?:\.[0-9]+)*)").expect("line regex"));
static UPPER_SPLIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\|\|?\s*").expect("upper split regex"));
static WILDCARD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[*x]").expect("wildcard regex"));

fn version_value(parts: [f64; 3]) -> Value {
    Value::Array(parts.into_iter().map(number).collect())
}

fn version_parts(parts: &[f64]) -> [f64; 3] {
    [
        parts.first().copied().unwrap_or(0.0),
        parts.get(1).copied().unwrap_or(0.0),
        parts.get(2).copied().unwrap_or(0.0),
    ]
}

fn read_version(value: &Value) -> [f64; 3] {
    let parts: Vec<f64> = value
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_f64().unwrap_or(0.0))
                .collect()
        })
        .unwrap_or_default();
    version_parts(&parts)
}

fn versions_order(left: [f64; 3], right: [f64; 3]) -> Ordering {
    (left[0] - right[0])
        .partial_cmp(&0.0)
        .unwrap_or(Ordering::Equal)
        .then_with(|| {
            (left[1] - right[1])
                .partial_cmp(&0.0)
                .unwrap_or(Ordering::Equal)
        })
        .then_with(|| {
            (left[2] - right[2])
                .partial_cmp(&0.0)
                .unwrap_or(Ordering::Equal)
        })
}

fn upper_object(version: [f64; 3], inclusive: bool) -> Value {
    let mut map = Map::new();
    map.insert("version".into(), version_value(version));
    map.insert("inclusive".into(), Value::Bool(inclusive));
    Value::Object(map)
}

fn bump_parts(parts: &[f64], index: usize) -> [f64; 3] {
    let end = index.min(parts.len());
    let mut next = parts[..end].to_vec();
    next.push(parts.get(index).copied().unwrap_or(0.0) + 1.0);
    version_parts(&next)
}

enum ClauseBound {
    Unbounded,
    Unreadable,
    Upper([f64; 3], bool),
}

fn clause_bound(clause: &str) -> ClauseBound {
    let Some(captures) = CLAUSE_RE.captures(clause) else {
        return if clause == "*" {
            ClauseBound::Unbounded
        } else {
            ClauseBound::Unreadable
        };
    };
    let operator = captures.get(1).map_or("", |group| group.as_str());
    let text = captures.get(2).map_or("", |group| group.as_str());
    let written: Vec<&str> = text.split('.').collect();
    let wild = written.iter().position(|part| WILDCARD_RE.is_match(part));
    let kept = match wild {
        Some(index) => &written[..index],
        None => &written[..],
    };
    let parts: Vec<f64> = kept
        .iter()
        .map(|part| part.parse::<f64>().unwrap_or(0.0))
        .collect();
    match operator {
        ">" | ">=" | "!=" => ClauseBound::Unbounded,
        "^" => ClauseBound::Upper(bump_parts(&parts, 0), false),
        "~" => ClauseBound::Upper(bump_parts(&parts, parts.len().saturating_sub(2)), false),
        "~>" => ClauseBound::Upper(bump_parts(&parts, parts.len().saturating_sub(1)), false),
        "<" => ClauseBound::Upper(version_parts(&parts), false),
        _ if wild.is_some() => {
            ClauseBound::Upper(bump_parts(&parts, parts.len().saturating_sub(1)), false)
        }
        _ => ClauseBound::Upper(version_parts(&parts), true),
    }
}

/// ```typescript
/// compareVersions(left: Version, right: Version): number
/// ```
pub fn compare_versions(left: &Value, right: &Value) -> CoreResult<f64> {
    let left = read_version(left);
    let right = read_version(right);
    Ok(if left[0] != right[0] {
        left[0] - right[0]
    } else if left[1] != right[1] {
        left[1] - right[1]
    } else {
        left[2] - right[2]
    })
}

/// ```typescript
/// version(parts: readonly number[]): Version
/// ```
pub fn version(parts: &[f64]) -> CoreResult<Value> {
    Ok(version_value(version_parts(parts)))
}

/// ```typescript
/// bump(parts: readonly number[], index: number): Upper
/// ```
pub fn bump(parts: &[f64], index: f64) -> CoreResult<Value> {
    let index = if index.is_finite() && index > 0.0 {
        index.floor() as usize
    } else {
        0
    };
    Ok(upper_object(bump_parts(parts, index), false))
}

/// ```typescript
/// clauseUpper(clause: string): Upper | null | undefined
/// ```
pub fn clause_upper(clause: &str) -> CoreResult<Option<Value>> {
    Ok(match clause_bound(clause) {
        ClauseBound::Unbounded => Some(Value::Null),
        ClauseBound::Unreadable => None,
        ClauseBound::Upper(version, inclusive) => Some(upper_object(version, inclusive)),
    })
}

fn split_whitespace(value: &str) -> Vec<String> {
    if value.is_empty() {
        return vec![String::new()];
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut has_current = false;
    for character in value.chars() {
        if character.is_whitespace() {
            if has_current {
                parts.push(std::mem::take(&mut current));
                has_current = false;
            }
        } else {
            has_current = true;
            current.push(character);
        }
    }
    if has_current {
        parts.push(current);
    }
    if parts.is_empty() {
        parts.push(String::new());
    }
    parts
}

/// ```typescript
/// groupUpper(group: string): Upper | undefined
/// ```
pub fn group_upper(group: &str) -> CoreResult<Option<Value>> {
    let joined = OPERATOR_SPACE_RE.replace_all(group, "${op}");
    let with_spaces = joined.replace(',', " ");
    let clauses_text = js_trim(&with_spaces);
    let mut lowest: Option<(Value, [f64; 3])> = None;
    for clause in split_whitespace(clauses_text) {
        match clause_bound(&clause) {
            ClauseBound::Unreadable => return Ok(None),
            ClauseBound::Unbounded => {}
            ClauseBound::Upper(version, inclusive) => {
                let lower = lowest.as_ref().is_some_and(|(_, existing)| {
                    versions_order(version, *existing) == Ordering::Less
                });
                if lowest.is_none() || lower {
                    lowest = Some((upper_object(version, inclusive), version));
                }
            }
        }
    }
    Ok(lowest.map(|(value, _)| value))
}

/// ```typescript
/// lineOf(rule: RegistryV2Rule): Version | undefined
/// ```
pub fn line_of(rule: &Value) -> CoreResult<Option<Value>> {
    let vers = rule
        .get("vers")
        .map(|value| js_string(Some(value)))
        .unwrap_or_default();
    let Some(captures) = LINE_RE.captures(&vers) else {
        return Ok(None);
    };
    let lower = captures.get(1).map_or("", |group| group.as_str());
    let parts: Vec<f64> = lower
        .split('.')
        .map(|part| part.parse::<f64>().unwrap_or(0.0))
        .collect();
    Ok(Some(version_value(version_parts(&parts))))
}

fn step_number(step: Option<&Value>) -> f64 {
    match step {
        None => 1.0,
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        Some(value) => js_string(Some(value)).parse::<f64>().unwrap_or(f64::NAN),
    }
}

fn permits(uppers: &[Option<Value>], line: [f64; 3]) -> bool {
    uppers.iter().any(|upper| {
        let Some(Value::Object(map)) = upper else {
            return false;
        };
        let bound = map
            .get("version")
            .map(read_version)
            .unwrap_or([0.0, 0.0, 0.0]);
        let inclusive = map
            .get("inclusive")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let order = versions_order(line, bound);
        order == Ordering::Less || (inclusive && order == Ordering::Equal)
    })
}

/// ```typescript
/// ceilingRule(rules: readonly RegistryV2Rule[], constraint: string, segment: number, step = 1): RegistryV2Rule | undefined
/// ```
pub fn ceiling_rule(
    rules: &[Value],
    constraint: &str,
    segment: f64,
    step: Option<&Value>,
) -> CoreResult<Option<Value>> {
    if constraint.encode_utf16().count() > 256 {
        return Ok(None);
    }
    let step = step_number(step);
    let groups: Vec<&str> = UPPER_SPLIT_RE.split(constraint).collect();
    let mut uppers = Vec::with_capacity(groups.len());
    for group in groups {
        uppers.push(group_upper(group)?);
    }
    if uppers.iter().any(Option::is_none) {
        return Ok(None);
    }
    let mut lines: Vec<(Value, [f64; 3])> = Vec::new();
    for rule in rules {
        if let Some(line) = line_of(rule)? {
            lines.push((rule.clone(), read_version(&line)));
        }
    }
    lines.sort_by(|left, right| versions_order(left.1, right.1));
    let Some((_, newest)) = lines.last() else {
        return Ok(None);
    };
    let segment_index = if segment.is_finite() && segment > 0.0 {
        segment.floor() as usize
    } else {
        0
    };
    let end = (segment_index + 1).min(3);
    let next_parts: Vec<f64> = newest
        .iter()
        .take(end)
        .enumerate()
        .map(|(index, part)| {
            if index == segment_index {
                part + step
            } else {
                *part
            }
        })
        .collect();
    let next = version_parts(&next_parts);
    if permits(&uppers, next) {
        return Ok(None);
    }
    Ok(lines
        .iter()
        .rev()
        .find(|(_, line)| permits(&uppers, *line))
        .map(|(rule, _)| rule.clone()))
}

fn fill_rule_defaults(value: &Value) -> Value {
    let mut map = value.as_object().cloned().unwrap_or_default();
    let ensure = |map: &mut Map<String, Value>, key: &str, fallback: Value| {
        if !map.contains_key(key) {
            map.insert(key.to_owned(), fallback);
        }
    };
    ensure(&mut map, "id", Value::String(String::new()));
    ensure(&mut map, "ecosystem", Value::String(String::new()));
    ensure(&mut map, "purl", Value::String(String::new()));
    ensure(&mut map, "vers", Value::String(String::new()));
    ensure(&mut map, "event", Value::String("end-of-life".into()));
    ensure(&mut map, "title", Value::String(String::new()));
    ensure(&mut map, "summary", Value::String(String::new()));
    ensure(&mut map, "severity", Value::String("info".into()));
    ensure(&mut map, "sources", Value::Array(Vec::new()));
    let provenance = map
        .entry("provenance".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(provenance) = provenance {
        ensure(provenance, "observedAt", Value::String(String::new()));
        ensure(provenance, "reviewedAt", Value::String(String::new()));
        ensure(provenance, "reviewer", Value::String(String::new()));
        ensure(provenance, "method", Value::String("manual".into()));
    } else {
        *provenance = Value::Object(Map::from_iter([
            ("observedAt".into(), Value::String(String::new())),
            ("reviewedAt".into(), Value::String(String::new())),
            ("reviewer".into(), Value::String(String::new())),
            ("method".into(), Value::String("manual".into())),
        ]));
    }
    Value::Object(map)
}

/// ```typescript
/// containingRule(rules: readonly RegistryV2Rule[], exact: string): RegistryV2Rule | undefined
/// ```
pub fn containing_rule(rules: &[Value], exact: &str) -> CoreResult<Option<Value>> {
    for rule in rules {
        let filled = fill_rule_defaults(rule);
        let Ok(parsed) = velella_ebb::rule_match::Rule::from_value(&filled) else {
            continue;
        };
        if matches!(
            velella_ebb::rule_match::rule_covers(&parsed, exact),
            Ok(true)
        ) {
            return Ok(Some(rule.clone()));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ceiling_and_containing_rules_match_the_baseline() {
        let rules = vec![
            json!({"id": "a", "vers": "vers:npm/>=18.0.0"}),
            json!({"id": "b", "vers": "vers:npm/>=20.0.0"}),
        ];
        assert_eq!(
            ceiling_rule(&rules, ">=18.0.0 <20.5.0", 0.0, Some(&json!(1))).unwrap(),
            Some(json!({"id": "b", "vers": "vers:npm/>=20.0.0"}))
        );
        assert_eq!(
            ceiling_rule(&rules, "^20.1.0", 0.0, Some(&json!(1))).unwrap(),
            Some(json!({"id": "b", "vers": "vers:npm/>=20.0.0"}))
        );
        let exact = vec![json!({"id": "a", "vers": "vers:npm/>=18.0.0|<19.0.0"})];
        assert_eq!(
            containing_rule(&exact, "18.5.0").unwrap(),
            Some(exact[0].clone())
        );
    }
}
