//! Port of `src/detectors/github-actions-dotnet.ts`.

use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::{
    InputScope, Node, NodeKind, Scalar, ScalarType, ScalarValue, expand_matrix, job_entries,
    map_get, parse_document, resolve_input,
};
use crate::port::required::js_trim;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupDotnetVersion {
    pub value: String,
    pub line: usize,
    pub expression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combinations: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<String>,
}

fn entries_of(node: &Node, scope: &InputScope) -> Vec<SetupDotnetVersion> {
    let Some(scalar) = node.scalar() else {
        return Vec::new();
    };
    let ScalarValue::String(text) = &scalar.value else {
        return Vec::new();
    };
    if scalar.scalar_type == ScalarType::BlockFolded {
        return vec![SetupDotnetVersion {
            value: js_trim(text).to_owned(),
            line: node.line,
            expression: true,
            combinations: None,
            job: None,
        }];
    }
    let block = scalar.scalar_type == ScalarType::BlockLiteral;
    let mut versions = Vec::new();
    for entry in resolve_input(scope, node) {
        let combinations = entry.combinations.clone();
        for (index, raw) in entry.value.split('\n').enumerate() {
            let value = js_trim(raw).to_owned();
            if value.is_empty() {
                continue;
            }
            versions.push(SetupDotnetVersion {
                expression: value.contains("${{"),
                value,
                line: if block {
                    entry.line + 1 + index
                } else {
                    entry.line
                },
                combinations: combinations.clone(),
                job: None,
            });
        }
    }
    versions
}

fn is_setup_dotnet(uses: &str) -> bool {
    uses.get(.."actions/setup-dotnet@".len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("actions/setup-dotnet@"))
}

fn step_versions(step: &Node, scope: &InputScope) -> Vec<SetupDotnetVersion> {
    if !step.is_map() {
        return Vec::new();
    }
    let uses = map_get(step, "uses").and_then(|node| match &node.kind {
        NodeKind::Scalar(Scalar {
            value: ScalarValue::String(text),
            ..
        }) => Some(text.as_str()),
        _ => None,
    });
    let Some(uses) = uses else {
        return Vec::new();
    };
    if !is_setup_dotnet(uses) {
        return Vec::new();
    }
    let Some(inputs) = map_get(step, "with") else {
        return Vec::new();
    };
    if !inputs.is_map() {
        return Vec::new();
    }
    let Some(version) = map_get(inputs, "dotnet-version") else {
        return Vec::new();
    };
    if !version.is_scalar() {
        return Vec::new();
    }
    let mut env = Vec::with_capacity(scope.env.len() + 1);
    env.push(map_get(step, "env").cloned());
    env.extend(scope.env.iter().cloned());
    let next_scope = InputScope {
        document: scope.document,
        matrix: scope.matrix.clone(),
        env,
    };
    entries_of(version, &next_scope)
}

fn job_versions(job: &Node, scope: &InputScope) -> Vec<SetupDotnetVersion> {
    let Some(steps) = map_get(job, "steps") else {
        return Vec::new();
    };
    let Some(items) = steps.seq_items() else {
        return Vec::new();
    };
    let matrix = expand_matrix(scope.document, job);
    let mut env = Vec::with_capacity(scope.env.len() + 1);
    env.push(map_get(job, "env").cloned());
    env.extend(scope.env.iter().cloned());
    let next_scope = InputScope {
        document: scope.document,
        matrix,
        env,
    };
    items
        .iter()
        .flat_map(|step| step_versions(step, &next_scope))
        .collect()
}

pub fn setup_dotnet_versions(contents: &str) -> Vec<SetupDotnetVersion> {
    let Some(document) = parse_document(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let scope = InputScope {
        document: &document,
        matrix: None,
        env: vec![map_get(&document.contents, "env").cloned()],
    };
    let mut versions = Vec::new();
    for entry in job_entries(&document.contents) {
        if !entry.value.is_map() {
            continue;
        }
        let job = entry
            .key
            .as_ref()
            .and_then(|key| key.scalar())
            .map(|scalar| scalar.value.as_js_string());
        for mut version in job_versions(&entry.value, &scope) {
            if let Some(job) = &job {
                version.job = Some(job.clone());
            }
            versions.push(version);
        }
    }
    versions
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DotnetVersionClass {
    Versions { lowest: String, highest: String },
    Unclassified { reason: String },
}

const UNBOUNDED: usize = 999_999;

pub fn classify_dotnet_version(value: &str) -> DotnetVersionClass {
    static LITERAL: OnceLock<Regex> = OnceLock::new();
    let regex = LITERAL.get_or_init(|| {
        Regex::new(r"(?i)^([0-9]+)(?:\.([0-9]+|x|\*))?(?:\.([0-9]+|x|\*|[0-9]xx))?$")
            .expect("dotnet version regex")
    });
    let Some(captures) = regex.captures(value) else {
        return DotnetVersionClass::Unclassified {
            reason: format!("\"{value}\" is not a plain version, so Offing does not read it"),
        };
    };
    let major = captures
        .get(1)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let minor = captures.get(2).map(|capture| capture.as_str());
    match minor {
        None => DotnetVersionClass::Versions {
            lowest: format!("{major}.0.0"),
            highest: format!("{major}.{UNBOUNDED}.{UNBOUNDED}"),
        },
        Some(minor) if minor.eq_ignore_ascii_case("x") || minor == "*" => {
            DotnetVersionClass::Versions {
                lowest: format!("{major}.0.0"),
                highest: format!("{major}.{UNBOUNDED}.{UNBOUNDED}"),
            }
        }
        Some(minor) => DotnetVersionClass::Versions {
            lowest: format!("{major}.{minor}.0"),
            highest: format!("{major}.{minor}.{UNBOUNDED}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_workflow(versions: &str) -> String {
        format!(
            "name: CI\njobs:\n  build:\n    steps:\n      - uses: actions/checkout@v7\n      - name: Setup .NET\n        uses: actions/setup-dotnet@v5\n        with:\n{versions}\n"
        )
    }

    #[test]
    fn reads_literal_and_multi_line_dotnet_versions_with_lines() {
        let literal = setup_dotnet_versions(&setup_workflow("          dotnet-version: '6.0.x'"));
        assert_eq!(
            literal,
            [SetupDotnetVersion {
                value: "6.0.x".to_owned(),
                line: 9,
                expression: false,
                combinations: None,
                job: Some("build".to_owned()),
            }]
        );
        let multi = setup_dotnet_versions(&setup_workflow(
            "          dotnet-version: |\n            5.0.x\n            6.0.100\n            10.0.x",
        ));
        assert_eq!(
            multi
                .iter()
                .map(|entry| (entry.value.as_str(), entry.line, entry.expression))
                .collect::<Vec<_>>(),
            [
                ("5.0.x", 10, false),
                ("6.0.100", 11, false),
                ("10.0.x", 12, false)
            ]
        );
    }

    #[test]
    fn marks_expressions_and_folded_values() {
        let multi = setup_dotnet_versions(&setup_workflow(
            "          dotnet-version: |\n            ${{ matrix.dotnet }}\n            6.x\n            7.0.100-preview.1",
        ));
        assert_eq!(
            multi
                .iter()
                .map(|entry| (entry.value.as_str(), entry.line, entry.expression))
                .collect::<Vec<_>>(),
            [
                ("${{ matrix.dotnet }}", 10, true),
                ("6.x", 11, false),
                ("7.0.100-preview.1", 12, false)
            ]
        );
        let workflow = "jobs:\n  test:\n    steps:\n      - uses: actions/setup-dotnet@v5\n        with:\n          dotnet-version: >\n            ${{ matrix.cfg.sdk }}\n";
        let folded = setup_dotnet_versions(workflow);
        assert_eq!(folded.len(), 1);
        assert_eq!(folded[0].value, "${{ matrix.cfg.sdk }}");
        assert_eq!(folded[0].line, 6);
        assert!(folded[0].expression);
        let matrix = "jobs:\n  test:\n    strategy:\n      matrix:\n        sdk: [6.0.x, 8.0.x]\n    steps:\n      - uses: actions/setup-dotnet@v5\n        with:\n          dotnet-version: ${{ matrix.sdk }}\n";
        let resolved = setup_dotnet_versions(matrix);
        assert_eq!(
            resolved
                .iter()
                .map(|entry| (
                    entry.value.as_str(),
                    entry.line,
                    entry.combinations.as_deref()
                ))
                .collect::<Vec<_>>(),
            [
                ("6.0.x", 5, Some(&["sdk=6.0.x".to_owned()][..])),
                ("8.0.x", 5, Some(&["sdk=8.0.x".to_owned()][..])),
            ]
        );
    }

    #[test]
    fn reads_setup_dotnet_only_and_composite_actions() {
        let workflow = "jobs:\n  build:\n    steps:\n      - uses: example/setup-dotnet-clone@v1\n        with:\n          dotnet-version: 5.0.x\n      - run: echo\n        with:\n          dotnet-version: 5.0.x\n";
        assert!(setup_dotnet_versions(workflow).is_empty());
        assert!(setup_dotnet_versions("jobs: [\n  - uses: actions/setup-dotnet@v5\n").is_empty());
        let composite = "runs:\n  using: composite\n  steps:\n    - uses: actions/setup-dotnet@v5\n      with:\n        dotnet-version: '8.0.x'\n";
        let versions = setup_dotnet_versions(composite);
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].job, None);
        assert_eq!(versions[0].line, 6);
    }

    #[test]
    fn classifies_release_lines() {
        assert_eq!(
            classify_dotnet_version("6.0.x"),
            DotnetVersionClass::Versions {
                lowest: "6.0.0".to_owned(),
                highest: "6.0.999999".to_owned()
            }
        );
        assert_eq!(
            classify_dotnet_version("22"),
            DotnetVersionClass::Versions {
                lowest: "22.0.0".to_owned(),
                highest: "22.999999.999999".to_owned()
            }
        );
        assert_eq!(
            classify_dotnet_version("6.0"),
            DotnetVersionClass::Versions {
                lowest: "6.0.0".to_owned(),
                highest: "6.0.999999".to_owned()
            }
        );
        assert_eq!(
            classify_dotnet_version("6.0.4xx"),
            DotnetVersionClass::Versions {
                lowest: "6.0.0".to_owned(),
                highest: "6.0.999999".to_owned()
            }
        );
        assert_eq!(
            classify_dotnet_version("7.0.100-preview.1"),
            DotnetVersionClass::Unclassified {
                reason: "\"7.0.100-preview.1\" is not a plain version, so Offing does not read it"
                    .to_owned()
            }
        );
    }
}
