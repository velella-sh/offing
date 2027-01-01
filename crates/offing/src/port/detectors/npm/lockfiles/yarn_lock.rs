//! Port of `src/detectors/npm/lockfiles/yarn-lock.ts`.

use crate::port::detectors::npm::lockfiles::shared::{LockData, add_edges, add_resolved};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static DEPENDENCY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^ {4}"?([^"\s:]+)"?"#).expect("dependency"));
static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s+version\s+["']?([^"'\s]+)["']?"#).expect("version"));
static HEADER_DEPS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {2}(?:dependencies|optionalDependencies):\s*$").expect("deps"));

fn package_name_from_yarn_selector(selector: &str) -> Option<String> {
    let clean = selector.trim().trim_matches('"');
    let separator = if clean.starts_with('@') {
        let slash = clean.find('/')?;
        clean[slash + 1..].find('@').map(|index| slash + 1 + index)
    } else {
        clean.find('@')
    };
    separator
        .filter(|index| *index > 0)
        .map(|index| clean[..index].to_owned())
}

pub fn parse_yarn_lock(contents: &str, data: &mut LockData) {
    let mut names: Vec<String> = Vec::new();
    let mut in_dependencies = false;
    for line in contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
    {
        if !line.is_empty()
            && !line.starts_with(|character: char| character.is_whitespace())
            && line.ends_with(':')
        {
            names = line[..line.len() - 1]
                .split(',')
                .filter_map(package_name_from_yarn_selector)
                .collect();
            in_dependencies = false;
            continue;
        }
        if line.starts_with("  ") && line.chars().nth(2).is_some_and(|c| !c.is_whitespace()) {
            in_dependencies = HEADER_DEPS.is_match(line);
        }
        let dependency = if in_dependencies {
            DEPENDENCY
                .captures(line)
                .and_then(|found| found.get(1))
                .map(|value| value.as_str().to_owned())
        } else {
            None
        };
        if let Some(dependency) = dependency {
            let section = serde_json::json!({ dependency.clone(): true });
            for name in &names {
                add_edges(&mut data.graph, name, &[Some(&section)]);
            }
        }
        if let Some(found) = VERSION.captures(line)
            && let Some(version) = found.get(1)
        {
            let version_value = Value::String(version.as_str().to_owned());
            for name in &names {
                add_resolved(&mut data.versions, name, &version_value);
            }
        }
    }
}
