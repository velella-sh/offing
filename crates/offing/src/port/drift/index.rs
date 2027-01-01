//! Port of `src/drift/index.ts`.

use std::cmp::Ordering;

use crate::port::detectors::package_support::locale_cmp;
use crate::port::drift::dotnet::DOTNET_COLLECTOR;
use crate::port::drift::elixir::{ELIXIR_DRIFT_COLLECTOR, ERLANG_DRIFT_COLLECTOR};
use crate::port::drift::go::GO_DRIFT_COLLECTOR;
use crate::port::drift::java::JAVA_COLLECTOR;
use crate::port::drift::nodejs::NODEJS_DRIFT_COLLECTOR;
use crate::port::drift::php::PHP_DRIFT_COLLECTOR;
use crate::port::drift::python::PYTHON_COLLECTOR;
use crate::port::drift::ruby::RUBY_DRIFT_COLLECTOR;
use crate::port::drift::rust::RUST_DRIFT_COLLECTOR;
use crate::port::drift::terraform::TERRAFORM_COLLECTOR;
use crate::port::drift::types::{
    DriftCollector, DriftReport, DriftSource, PinKind, RuntimeDrift, RuntimePin, js_trim,
};
use crate::port::required::CoreResult;

/// Every built-in collector, one per runtime.
pub const DRIFT_COLLECTORS: &[DriftCollector] = &[
    GO_DRIFT_COLLECTOR,
    PYTHON_COLLECTOR,
    RUST_DRIFT_COLLECTOR,
    DOTNET_COLLECTOR,
    JAVA_COLLECTOR,
    RUBY_DRIFT_COLLECTOR,
    NODEJS_DRIFT_COLLECTOR,
    TERRAFORM_COLLECTOR,
    PHP_DRIFT_COLLECTOR,
    ELIXIR_DRIFT_COLLECTOR,
    ERLANG_DRIFT_COLLECTOR,
];

/// Compares dotted numeric releases such as `3.9` and `3.11`; non-numeric parts compare as text.
pub fn compare_releases(a: &str, b: &str) -> f64 {
    let left: Vec<&str> = a.split('.').collect();
    let right: Vec<&str> = b.split('.').collect();
    for index in 0..left.len().max(right.len()) {
        let l = left.get(index).copied().unwrap_or("0");
        let r = right.get(index).copied().unwrap_or("0");
        let ln = js_number(l);
        let rn = js_number(r);
        let order = if is_integer(ln) && is_integer(rn) {
            ln - rn
        } else {
            match locale_cmp(l, r) {
                Ordering::Less => -1.0,
                Ordering::Equal => 0.0,
                Ordering::Greater => 1.0,
            }
        };
        if order != 0.0 {
            return order;
        }
    }
    0.0
}

fn radix_digit(character: char, radix: u32) -> Option<u32> {
    let digit = match character {
        '0'..='9' => character as u32 - '0' as u32,
        'a'..='f' => character as u32 - 'a' as u32 + 10,
        'A'..='F' => character as u32 - 'A' as u32 + 10,
        _ => return None,
    };
    (digit < radix).then_some(digit)
}

fn radix_number(digits: &str, radix: u32) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return 0.0;
    }
    let bits_per_digit = match radix {
        16 => 4,
        8 => 3,
        _ => 1,
    };
    let first_digit = radix_digit(digits.chars().next().unwrap_or('0'), radix);
    let Some(first_digit) = first_digit else {
        return f64::NAN;
    };
    let bit_length =
        (digits.len() - 1) * bits_per_digit + (32 - first_digit.leading_zeros() as usize);
    if bit_length > 1024 {
        return f64::INFINITY;
    }
    let mut limbs: Vec<u32> = vec![0];
    for character in digits.chars() {
        let Some(digit) = radix_digit(character, radix) else {
            return f64::NAN;
        };
        let mut carry = digit;
        for limb in &mut limbs {
            let value = (*limb as u64) * (radix as u64) + carry as u64;
            *limb = (value % 1_000_000_000) as u32;
            carry = (value / 1_000_000_000) as u32;
        }
        while carry != 0 {
            limbs.push(carry % 1_000_000_000);
            carry /= 1_000_000_000;
        }
    }
    let mut decimal = limbs.last().copied().unwrap_or(0).to_string();
    for limb in limbs.iter().rev().skip(1) {
        decimal.push_str(&format!("{limb:09}"));
    }
    decimal.parse::<f64>().unwrap_or(f64::INFINITY)
}

fn js_number(text: &str) -> f64 {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    let prefixed = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .map(|digits| (digits, 16));
    let prefixed = prefixed
        .or_else(|| {
            trimmed
                .strip_prefix("0b")
                .or_else(|| trimmed.strip_prefix("0B"))
                .map(|digits| (digits, 2))
        })
        .or_else(|| {
            trimmed
                .strip_prefix("0o")
                .or_else(|| trimmed.strip_prefix("0O"))
                .map(|digits| (digits, 8))
        });
    if let Some((digits, radix)) = prefixed {
        if digits.starts_with(['+', '-']) {
            return f64::NAN;
        }
        return radix_number(digits, radix);
    }
    match trimmed {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if trimmed.to_ascii_lowercase().contains("inf") {
        return f64::NAN;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

fn is_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0
}

fn by_location(a: &RuntimePin, b: &RuntimePin) -> Ordering {
    locale_cmp(&a.path, &b.path)
        .then_with(|| a.line.cmp(&b.line))
        .then_with(|| locale_cmp(&a.source, &b.source))
}

/// True when `directory` is `scope` itself or a subdirectory of it; the root scope contains every directory.
pub fn scope_contains(scope: &str, directory: &str) -> bool {
    scope == "." || directory == scope || directory.starts_with(&format!("{scope}/"))
}

/// The lowest release among the pins that apply to a floor's directory: the nearest scoped pin's releases when one
/// applies, else repository-wide. An unscoped floor has no directory, so the caller falls back to every pin.
pub fn lowest_in_scope(directory: Option<&str>, pins: &[RuntimePin]) -> Option<String> {
    let directory = directory?;
    let mut depth: i64 = -1;
    let mut lowest: Option<String> = None;
    for pin in pins {
        let Some(scope) = pin.scope.as_deref() else {
            continue;
        };
        let Some(release) = pin.release.as_deref() else {
            continue;
        };
        if !scope_contains(scope, directory) {
            continue;
        }
        let scope_depth = if scope == "." {
            0
        } else {
            scope.split('/').count() as i64
        };
        if scope_depth < depth {
            continue;
        }
        if scope_depth > depth {
            depth = scope_depth;
            lowest = None;
        }
        if lowest
            .as_deref()
            .is_none_or(|current| compare_releases(release, current) < 0.0)
        {
            lowest = Some(release.to_owned());
        }
    }
    lowest
}

/// Runs every collector over a repository and reports, per runtime, whether its pins agree. Deterministic.
pub fn analyze_drift(root: &str, collectors: Option<&[DriftCollector]>) -> CoreResult<DriftReport> {
    let collectors = collectors.unwrap_or(DRIFT_COLLECTORS);
    let mut runtimes = Vec::new();
    for collector in collectors {
        let mut pins = collector.collect(root)?;
        pins.sort_by(by_location);
        if pins.is_empty() {
            continue;
        }
        let pinned: Vec<RuntimePin> = pins
            .iter()
            .filter(|pin| pin.kind == PinKind::Pin && pin.release.is_some())
            .cloned()
            .collect();
        let mut releases: Vec<String> = Vec::new();
        for pin in &pinned {
            if let Some(release) = pin.release.as_ref()
                && !releases.contains(release)
            {
                releases.push(release.clone());
            }
        }
        releases.sort_by(|a, b| compare_releases(a, b).total_cmp(&0.0));
        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        for pin in &pinned {
            let Some(release) = pin.release.as_ref() else {
                continue;
            };
            let key = pin.group.clone().unwrap_or_else(|| {
                format!(
                    "{}\u{0}{}\u{0}{}\u{0}{}",
                    pin.path, pin.line, pin.source, pin.raw
                )
            });
            match groups.iter_mut().find(|(existing, _)| *existing == key) {
                Some((_, alternatives)) => {
                    if !alternatives.contains(release) {
                        alternatives.push(release.clone());
                    }
                }
                None => groups.push((key, vec![release.clone()])),
            }
        }
        let mut common: Option<Vec<String>> = None;
        for (_, alternatives) in &groups {
            common = Some(match common {
                None => alternatives.clone(),
                Some(current) => current
                    .into_iter()
                    .filter(|release| alternatives.contains(release))
                    .collect(),
            });
        }
        let lowest = releases.first().cloned();
        let floor_conflicts: Vec<RuntimePin> = match lowest.as_deref() {
            None => Vec::new(),
            Some(lowest) => pins
                .iter()
                .filter(|pin| {
                    if pin.kind != PinKind::Floor {
                        return false;
                    }
                    let Some(release) = pin.release.as_deref() else {
                        return false;
                    };
                    let baseline = lowest_in_scope(pin.scope.as_deref(), &pinned)
                        .unwrap_or_else(|| lowest.to_owned());
                    compare_releases(release, &baseline) > 0.0
                })
                .cloned()
                .collect(),
        };
        runtimes.push(RuntimeDrift {
            runtime: collector.runtime.to_owned(),
            pins,
            releases,
            floor_conflicts,
            drifted: common.is_some_and(|common| common.is_empty()),
        });
    }
    runtimes.sort_by(|a, b| locale_cmp(&a.runtime, &b.runtime));
    Ok(DriftReport {
        schema_version: "offing.drift.v1".to_owned(),
        runtimes,
    })
}

#[allow(dead_code)]
fn _unused(_: fn(&str, Option<&[DriftCollector]>) -> CoreResult<DriftReport>) {}
