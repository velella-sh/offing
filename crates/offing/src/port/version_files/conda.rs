//! Port of `src/version-files/conda.ts`.

use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::{
    Node, Scalar, ScalarValue, map_get, parse_document,
};
use crate::port::required::js_trim;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CondaEntry {
    pub raw: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CondaPython {
    pub raw: String,
    pub line: usize,
    pub version: String,
    pub operator: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CondaEnvironment {
    pub python: Vec<CondaPython>,
    pub pip: Vec<CondaEntry>,
}

impl CondaEnvironment {
    fn empty() -> Self {
        Self {
            python: Vec::new(),
            pip: Vec::new(),
        }
    }
}

/// Read a scalar string node as a conda entry with its one-based line.
pub fn parse_conda_environment_entry(node: &Node) -> Option<CondaEntry> {
    let Scalar {
        value: ScalarValue::String(raw),
        ..
    } = node.scalar()?
    else {
        return None;
    };
    Some(CondaEntry {
        raw: js_trim(raw).to_owned(),
        line: node.line,
    })
}

fn is_js_whitespace(character: char) -> bool {
    character.is_whitespace()
        || matches!(
            character,
            '\u{feff}'
                | '\u{00a0}'
                | '\u{1680}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
        )
}

fn strip_equals_build(version: &str) -> String {
    if let Some(position) = version.rfind('=') {
        let after = &version[position + 1..];
        if !after.is_empty() && !after.contains('=') && !after.contains(',') {
            return version[..position].to_owned();
        }
    }
    version.to_owned()
}

fn match_python(raw: &str) -> Option<(String, String)> {
    static CHANNEL: OnceLock<Regex> = OnceLock::new();
    static COMMAS: OnceLock<Regex> = OnceLock::new();
    static SPEC: OnceLock<Regex> = OnceLock::new();
    let channel =
        CHANNEL.get_or_init(|| Regex::new(r"^(?:[A-Za-z0-9_-]+::)?").expect("conda channel regex"));
    let commas = COMMAS.get_or_init(|| Regex::new(r"\s*,\s*").expect("conda comma regex"));
    let spec = SPEC.get_or_init(|| {
        Regex::new(r"(?i)^\s*(>=|<=|>|<|==|=|~=|!=)?\s*(\S+)(?:\s+[A-Za-z0-9_.*-]+)?$")
            .expect("conda python spec regex")
    });
    let normalized = commas.replace_all(raw, ",");
    let prefix = channel
        .find(&normalized)
        .map(|found| found.end())
        .unwrap_or(0);
    let remainder = &normalized[prefix..];
    if remainder.len() < 6 || !remainder.as_bytes()[..6].eq_ignore_ascii_case(b"python") {
        return None;
    }
    let rest = &remainder[6..];
    let first = rest.chars().next()?;
    if !(is_js_whitespace(first) || matches!(first, '<' | '>' | '=' | '!' | '~')) {
        return None;
    }
    let captures = spec.captures(rest)?;
    let operator = captures
        .get(1)
        .map(|capture| capture.as_str())
        .unwrap_or("")
        .to_owned();
    let version = captures.get(2)?.as_str().to_owned();
    let version = if operator == "=" {
        strip_equals_build(&version)
    } else {
        version
    };
    Some((operator, version))
}

/// Read direct Conda Python specs and pip requirements, with their YAML scalar lines.
pub fn parse_conda_environment(contents: &str) -> CondaEnvironment {
    let mut result = CondaEnvironment::empty();
    if contents.len() > 1024 * 1024 {
        return result;
    }
    let Some(document) = parse_document(contents) else {
        return result;
    };
    if !document.contents.is_map() {
        return result;
    }
    let Some(dependencies) = map_get(&document.contents, "dependencies") else {
        return result;
    };
    let Some(items) = dependencies.seq_items() else {
        return result;
    };
    for item in items {
        if item.is_map()
            && let Some(pip_items) = map_get(item, "pip").and_then(|node| node.seq_items())
        {
            for requirement in pip_items {
                if let Some(value) = parse_conda_environment_entry(requirement) {
                    result.pip.push(value);
                }
            }
        }
        let Some(value) = parse_conda_environment_entry(item) else {
            continue;
        };
        let Some((operator, version)) = match_python(&value.raw) else {
            continue;
        };
        result.python.push(CondaPython {
            raw: value.raw,
            line: value.line,
            version,
            operator,
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENVIRONMENT: &str =
        include_str!("../../../../../tests/fixtures/version-files/conda/environment.yml");

    #[test]
    fn reads_fixture_conda_python_and_pip_entries_with_lines() {
        let parsed = parse_conda_environment(ENVIRONMENT);
        assert_eq!(
            parsed.python,
            [CondaPython {
                raw: "python=3.8".to_owned(),
                line: 6,
                version: "3.8".to_owned(),
                operator: "=".to_owned()
            }]
        );
        assert_eq!(
            parsed.pip,
            [
                CondaEntry {
                    raw: "jupyterlite==0.1.0b10".to_owned(),
                    line: 131
                },
                CondaEntry {
                    raw: "sphinx-toggleprompt".to_owned(),
                    line: 132
                },
            ]
        );
    }

    #[test]
    fn matches_specs_channels_comments_and_ignores_non_python_packages() {
        let contents = [
            "dependencies:",
            "  - python >=3.8, <3.11",
            "  - python-dateutil",
            "  - python <3.11",
            "  - conda-forge::python=3.9=0",
            "  - pip:",
            "      - nose==1.3.7",
        ]
        .join("\n");
        let parsed = parse_conda_environment(&contents);
        assert_eq!(
            parsed
                .python
                .iter()
                .map(|entry| (
                    entry.raw.as_str(),
                    entry.operator.as_str(),
                    entry.version.as_str(),
                    entry.line
                ))
                .collect::<Vec<_>>(),
            [
                ("python >=3.8, <3.11", ">=", "3.8,<3.11", 2),
                ("python <3.11", "<", "3.11", 4),
                ("conda-forge::python=3.9=0", "=", "3.9", 5),
            ]
        );
        assert_eq!(
            parsed.pip,
            [CondaEntry {
                raw: "nose==1.3.7".to_owned(),
                line: 7
            }]
        );
    }

    #[test]
    fn malformed_or_oversized_environment_is_empty() {
        assert_eq!(
            parse_conda_environment("dependencies: [unclosed"),
            CondaEnvironment::empty()
        );
        assert_eq!(
            parse_conda_environment("- python=3.8\n"),
            CondaEnvironment::empty()
        );
        let oversized = format!(
            "# {}\ndependencies:\n  - python=3.8\n",
            "x".repeat(1024 * 1024)
        );
        assert_eq!(
            parse_conda_environment(&oversized),
            CondaEnvironment::empty()
        );
    }
}
