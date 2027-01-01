//! Port of `src/fix/codemods/shared/python-ini.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::python::parse_ini::{IniFile, collect_ini_runtime};
use crate::port::detectors::special_support::{JS_SPACE_INNER, js_space_pattern};
use crate::port::usage::support::is_js_whitespace;
use crate::types::Finding;

static SIMPLE_BOUND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^(>={}*)([0-9]+\.[0-9]+(?:\.[0-9]+)?)$",
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    let space = js_space_pattern(r"\s");
    Regex::new(&format!(
        r"^({space}*python_requires{space}*[=:]{space}*)([^#;]+)(.*)$"
    ))
    .unwrap()
});
static TOX_LINE: LazyLock<Regex> = LazyLock::new(|| {
    let space = js_space_pattern(r"\s");
    Regex::new(&format!(
        r"^({space}*(?:envlist|env_list){space}*[=:]{space}*|{space}*)(.*?)({space}*(?:[#;].*)?\r?)$"
    ))
    .unwrap()
});
static TOX_FACTOR: LazyLock<FancyRegex> = LazyLock::new(|| {
    let space = js_space_pattern(r"\s");
    FancyRegex::new(
        &r"(^|-)py([0-9]{2,3}|\{[0-9]{2,3}(?:,SPACE*[0-9]{2,3})*\})(?=-|$)"
            .replace("SPACE", &space),
    )
    .unwrap()
});
static TOX_ENVIRONMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&r"(?:[^,SPACE{}]+|\{[^{}]*\})+".replace("SPACE", JS_SPACE_INNER)).unwrap()
});

fn raise_setup_cfg(line: &str, original: &str, supported: &str) -> Option<String> {
    let bound = SIMPLE_BOUND.captures(original)?;
    let assignment = ASSIGNMENT.captures(line)?;
    let value = assignment.get(2)?.as_str();
    if value.trim_end_matches(is_js_whitespace) != original {
        return None;
    }
    let prefix = bound.get(1)?.as_str();
    Some(line.replacen(original, &format!("{prefix}{supported}"), 1))
}

fn number_text(value: &str) -> String {
    value
        .parse::<u32>()
        .map(|number| number.to_string())
        .unwrap_or_else(|_| value.to_owned())
}

fn raise_tox(line: &str, versions: &HashSet<String>, supported: &str) -> String {
    let Some(matched) = TOX_LINE.captures(line) else {
        return line.to_owned();
    };
    let environments = matched.get(2).map(|m| m.as_str()).unwrap_or("");
    if environments.is_empty() {
        return line.to_owned();
    }
    let replacement = supported.replacen(".", "", 1);
    let update = |environment: &str| -> String {
        TOX_FACTOR
            .replace_all(environment, |captures: &fancy_regex::Captures<'_>| {
                let prefix = captures.get(1).map(|m| m.as_str()).unwrap_or("");
                let pin = captures.get(2).map(|m| m.as_str()).unwrap_or("");
                let pins: Vec<String> = pin
                    .replace(['{', '}'], "")
                    .split(',')
                    .map(|key| key.trim_start().to_owned())
                    .collect();
                let mut changed: Vec<String> = Vec::new();
                for key in &pins {
                    let mut chars = key.chars();
                    let family = chars.next().map(|c| c.to_string()).unwrap_or_default();
                    let number = number_text(&chars.collect::<String>());
                    let version = format!("{family}.{number}");
                    let next = if versions.contains(&version) {
                        replacement.clone()
                    } else {
                        key.clone()
                    };
                    changed.push(next);
                }
                let unchanged = changed
                    .iter()
                    .zip(pins.iter())
                    .all(|(left, right)| left == right);
                if unchanged {
                    return format!("{prefix}py{pin}");
                }
                let mut unique: Vec<String> = Vec::new();
                for key in changed {
                    if !unique.contains(&key) {
                        unique.push(key);
                    }
                }
                if unique.len() == 1 {
                    format!("{prefix}py{}", unique[0])
                } else {
                    format!("{prefix}py{{{}}}", unique.join(","))
                }
            })
            .into_owned()
    };
    let updated = TOX_ENVIRONMENT
        .replace_all(environments, |captures: &regex::Captures| {
            update(&captures[0])
        })
        .into_owned();
    format!(
        "{}{}{}",
        matched.get(1).map(|m| m.as_str()).unwrap_or(""),
        updated,
        matched.get(3).map(|m| m.as_str()).unwrap_or("")
    )
}

fn edit_line(name: IniFile, line: &str, values: &[String], supported: &str) -> Option<String> {
    if name == IniFile::SetupCfg {
        return values
            .first()
            .and_then(|value| raise_setup_cfg(line, value, supported));
    }
    let mut versions = HashSet::new();
    for value in values {
        let left = format!("{value}.0");
        let right = format!("{supported}.0");
        if semver_shim::compare(&left, &right).is_ok_and(|order| order < 0) {
            versions.insert(value.clone());
        }
    }
    Some(raise_tox(line, &versions, supported))
}

/// Only edits options the existing INI parser assigned to the affected project's Python runtime.
pub fn rewrite_python_ini(
    name: IniFile,
    path: &str,
    source: &str,
    findings: &[Finding],
    supported: &str,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> String {
    let mut lines: Vec<String> = source.split('\n').map(str::to_owned).collect();
    let declarations = collect_ini_runtime(path, source, name).unwrap_or_default();
    let mut targeted_lines: Vec<f64> = Vec::new();
    for finding in findings {
        let line = finding.location.line.unwrap_or(0.0);
        if !targeted_lines.contains(&line) {
            targeted_lines.push(line);
        }
    }
    for line in targeted_lines {
        let index = (line.fract() == 0.0 && line >= 1.0)
            .then(|| line as usize - 1)
            .filter(|index| *index < lines.len());
        let original = index.map(|index| lines[index].clone());
        let values: Vec<String> = declarations
            .iter()
            .filter(|declaration| declaration.line == line)
            .map(|declaration| declaration.value.clone())
            .collect();
        let edited = original
            .as_deref()
            .and_then(|original| edit_line(name, original, &values, supported));
        if let (Some(index), Some(edited)) = (index, edited.as_ref())
            && original.as_deref() != Some(edited.as_str())
        {
            lines[index] = edited.clone();
            continue;
        }
        for finding in findings {
            if finding.location.line.unwrap_or(0.0) == line {
                refuse(
                    finding,
                    if name == IniFile::SetupCfg {
                        "The python_requires constraint needs a single literal lower bound."
                    } else {
                        "The tox environment is not a supported literal Python version or factor."
                    },
                );
            }
        }
    }
    lines.join("\n")
}
