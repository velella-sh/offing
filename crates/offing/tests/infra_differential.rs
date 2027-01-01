use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use indexmap::IndexMap;
use offing::differential::{Outcome, replay};
use offing::port::detectors::ci_images::parse_azure_pipelines::parse_azure_pipelines;
use offing::port::detectors::ci_images::parse_circleci::parse_circleci;
use offing::port::detectors::ci_images::parse_gitlab_ci::{gitlab_references, parse_gitlab_ci};
use offing::port::detectors::ci_images::parse_jenkinsfile::parse_jenkinsfile;
use offing::port::detectors::ci_images::parse_yaml_ci::{
    parse_bitbucket_pipelines, parse_buildkite, parse_cloud_build, parse_container_steps,
    parse_travis,
};
use offing::port::detectors::ci_images::reference::{CiReference, classify_references};
use offing::port::detectors::database::parse_terraform::parse_database_terraform;
use offing::port::detectors::kubernetes::helm_charts::{
    chart_publishers, chart_purl, chart_version, repository_address,
};
use offing::port::detectors::kubernetes::index::{
    FileKind, KubernetesDetector, candidate_files, helm_repository_purl,
    kubernetes_detector_analyze_with_rules, kubernetes_detector_scan_with_rules,
    looks_like_helm_template_output,
};
use offing::port::detectors::kubernetes::parse_helm::{parse_chart, parse_template};
use offing::port::detectors::kubernetes::parse_kustomize::parse_kustomization;
use offing::port::detectors::kubernetes::parse_manifest::parse_manifest;
use offing::port::detectors::kubernetes::parse_releases::{parse_argo, parse_helmfile};
use offing::port::detectors::nix_bazel::parse::{
    parse_bazel_version, parse_flake_lock, parse_module_bazel,
};
use offing::port::detectors::nix_bazel::{NixBazelDetector, nix_bazel_scan_with_rules};
use offing::port::detectors::serverless::index::{
    ServerlessDetector, candidate_purls, serverless_detector_analyze_with_rules,
    serverless_detector_scan_with_rules,
};
use offing::port::detectors::serverless::parse_code::parse_code;
use offing::port::detectors::serverless::parse_serverless_yml::{
    parse_app_yaml, parse_serverless_yml,
};
use offing::port::detectors::serverless::parse_template::{
    named_functions, parse_template as parse_serverless_template,
};
use offing::port::detectors::serverless::parse_tf::parse_tf;
use offing::port::detectors::shell::index::{
    ShellDetector, shell_detector_analyze_with_rules, shell_detector_scan_with_rules,
};
use offing::port::detectors::shell::parse_powershell::parse_power_shell;
use offing::port::detectors::shell::parse_workflow::parse_workflow;
use offing::port::detectors::terraform::hcl::{
    HclSource, attribute_values, closing_brace, direct_blocks, heredoc_end, is_heredoc_start,
    line_at, prepare_hcl, string_attributes,
};
use offing::port::detectors::terraform::index::{
    TerraformDetector, terraform_detector_analyze_with_rules, terraform_detector_scan_with_rules,
};
use offing::port::detectors::terraform::kubernetes::parse_managed_kubernetes;
use offing::port::detectors::terraform::parse_lock::parse_terraform_lock;
use offing::port::detectors::terraform::parse_terraform::{
    parse_terraform_file, parse_terraform_legacy,
};
use offing::port::detectors::terraform::plan::{
    TerraformPlanDeclaration, json_string_lines, parse_terraform_plan_json, plan_declaration_line,
};
use offing::port::required::{CoreResult, JsError};
use offing::types::DetectorContext;
use serde::Serialize;
use serde_json::{Value, json};

const CORPUS: &str = include_str!("../../../rust/module-cases/infra.json");
const RULES: &str = include_str!("../../../rust/module-cases/infra-rules.json");

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(float) = number.as_f64()
                && number.is_f64()
                && float.is_finite()
                && float.fract() == 0.0
                && float.abs() <= 9_007_199_254_740_992.0
            {
                return Value::Number(serde_json::Number::from(float as i64));
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize(item)))
                .collect(),
        ),
        other => other,
    }
}

fn value<T: Serialize>(item: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(item).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn optional<T: Serialize>(item: Option<T>) -> Result<Outcome, String> {
    match item {
        Some(item) => value(item),
        None => Ok(Outcome::Undefined),
    }
}

fn js_error(error: JsError) -> Outcome {
    Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn result<T: Serialize>(item: CoreResult<T>) -> Result<Outcome, String> {
    match item {
        Ok(item) => value(item),
        Err(error) => Ok(js_error(error)),
    }
}

fn text(input: &Value) -> Result<&str, String> {
    input
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| "input text is missing".to_owned())
}

fn usize_field(input: &Value, key: &str) -> Result<usize, String> {
    input
        .get(key)
        .and_then(Value::as_u64)
        .map(|value| value as usize)
        .ok_or_else(|| format!("input {key} is missing"))
}

fn rules_for(input: &Value) -> Result<Vec<Value>, String> {
    if let Some(rules) = input.get("rules") {
        return rules
            .as_array()
            .cloned()
            .ok_or_else(|| "input rules is not an array".to_owned());
    }
    let key = input
        .get("rulesRef")
        .and_then(Value::as_str)
        .ok_or_else(|| "input rulesRef is missing".to_owned())?;
    let all: Value = serde_json::from_str(RULES).map_err(|error| error.to_string())?;
    all.get(key)
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| format!("rulesRef {key} is missing"))
}

fn temp_root(input: &Value) -> Result<(PathBuf, String), String> {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("offing-infra-{}-{id}", std::process::id()));
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    if let Some(files) = input.get("files").and_then(Value::as_object) {
        for (name, contents) in files {
            let target = directory.join(name);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            let contents = contents
                .as_str()
                .ok_or_else(|| format!("file {name} is not text"))?;
            fs::write(&target, contents).map_err(|error| error.to_string())?;
        }
    }
    let root = directory.to_string_lossy().into_owned();
    Ok((directory, root))
}

fn detector(input: &Value) -> Result<Outcome, String> {
    let name = input
        .get("detector")
        .and_then(Value::as_str)
        .ok_or_else(|| "detector name is missing".to_owned())?;
    let method = input
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("scan");
    let rules = rules_for(input)?;
    let (directory, root) = temp_root(input)?;
    let context = DetectorContext {
        root,
        scanned_at: None,
    };
    let result = match (name, method) {
        ("terraform", "scan") => result(terraform_detector_scan_with_rules(&context, &rules)),
        ("terraform", "analyze") => result(terraform_detector_analyze_with_rules(&context, &rules)),
        ("kubernetes", "scan") => result(kubernetes_detector_scan_with_rules(&context, &rules)),
        ("kubernetes", "analyze") => {
            result(kubernetes_detector_analyze_with_rules(&context, &rules))
        }
        ("serverless", "scan") => result(serverless_detector_scan_with_rules(&context, &rules)),
        ("serverless", "analyze") => {
            result(serverless_detector_analyze_with_rules(&context, &rules))
        }
        ("shell", "scan") => result(shell_detector_scan_with_rules(&context, &rules)),
        ("shell", "analyze") => result(shell_detector_analyze_with_rules(&context, &rules)),
        ("nix-bazel", "scan") => result(nix_bazel_scan_with_rules(&context, &rules)),
        _ => Err(format!("unknown detector {name}/{method}")),
    };
    let _ = fs::remove_dir_all(&directory);
    result
}

fn blocks_json(hcl: &HclSource, start: usize, end: usize) -> Value {
    Value::Array(
        direct_blocks(hcl, start, end)
            .into_iter()
            .map(|block| {
                json!({
                    "name": block.name,
                    "header": block.header,
                    "bodyStart": block.body_start,
                    "bodyEnd": block.body_end,
                })
            })
            .collect(),
    )
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "input op is missing".to_owned())?;
    match op {
        "ci.reference" => {
            let references: Vec<CiReference> = serde_json::from_value(
                input
                    .get("references")
                    .cloned()
                    .ok_or_else(|| "references missing".to_owned())?,
            )
            .map_err(|error| error.to_string())?;
            value(classify_references(&references))
        }
        "ci.azure" => value(parse_azure_pipelines(text(input)?)),
        "ci.circleci" => value(parse_circleci(text(input)?)),
        "ci.gitlab" => value(parse_gitlab_ci(text(input)?)),
        "ci.gitlabRefs" => value(gitlab_references(text(input)?)),
        "ci.jenkins" => value(parse_jenkinsfile(text(input)?)),
        "ci.bitbucket" => value(parse_bitbucket_pipelines(text(input)?)),
        "ci.container" => value(parse_container_steps(text(input)?)),
        "ci.buildkite" => value(parse_buildkite(text(input)?)),
        "ci.cloudbuild" => value(parse_cloud_build(text(input)?)),
        "ci.travis" => value(parse_travis(text(input)?)),
        "kube.manifest" => value(parse_manifest(text(input)?)),
        "kube.candidateFiles" => {
            let (directory, root) = temp_root(input)?;
            let files = candidate_files(&root)
                .into_iter()
                .map(|candidate| {
                    let relative = std::path::Path::new(&candidate.file)
                        .strip_prefix(std::path::Path::new(&root))
                        .map(|path| path.to_string_lossy().replace('\\', "/"))
                        .unwrap_or_else(|_| candidate.file.clone());
                    let kind = match candidate.kind {
                        FileKind::Manifest => "manifest",
                        FileKind::Template => "template",
                        FileKind::Kustomization => "kustomization",
                        FileKind::Chart => "chart",
                    };
                    json!({ "file": relative, "kind": kind })
                })
                .collect::<Vec<_>>();
            let _ = fs::remove_dir_all(&directory);
            value(files)
        }
        "kube.kustomization" => value(parse_kustomization(text(input)?)),
        "kube.chart" => value(parse_chart(text(input)?)),
        "kube.template" => value(parse_template(text(input)?)),
        "kube.argo" => value(parse_argo(text(input)?)),
        "kube.helmfile" => value(parse_helmfile(text(input)?)),
        "kube.looksLike" => value(looks_like_helm_template_output(text(input)?)),
        "kube.helmRepositoryPurl" => optional(helm_repository_purl(
            input.get("value").and_then(Value::as_str).unwrap_or(""),
        )),
        "kube.repositoryAddress" => optional(repository_address(
            input.get("value").and_then(Value::as_str).unwrap_or(""),
        )),
        "kube.chartVersion" => optional(chart_version(input.get("value").and_then(Value::as_str))),
        "kube.chartPublishers" => {
            let rules = input
                .get("rules")
                .and_then(Value::as_array)
                .ok_or_else(|| "chartPublishers rules missing".to_owned())?;
            let publishers = chart_publishers(rules);
            value(publishers)
        }
        "kube.chartPurl" => {
            let publishers: IndexMap<String, String> = serde_json::from_value(
                input
                    .get("publishers")
                    .cloned()
                    .ok_or_else(|| "publishers missing".to_owned())?,
            )
            .map_err(|error| error.to_string())?;
            let repository = input
                .get("repository")
                .and_then(Value::as_str)
                .unwrap_or("");
            let name = input.get("name").and_then(Value::as_str).unwrap_or("");
            optional(chart_purl(repository, name, &publishers))
        }
        "tf.file" => value(parse_terraform_file(text(input)?)),
        "tf.legacy" => value(parse_terraform_legacy(text(input)?)),
        "tf.managedKubernetes" => value(parse_managed_kubernetes(text(input)?)),
        "tf.lock" => value(parse_terraform_lock(text(input)?)),
        "tf.plan" => value(parse_terraform_plan_json(text(input)?)),
        "tf.jsonStringLines" => {
            let pairs: Vec<(String, usize)> = json_string_lines(text(input)?).into_iter().collect();
            value(pairs)
        }
        "tf.planLine" => {
            let lines = json_string_lines(text(input)?);
            let declaration: TerraformPlanDeclaration = serde_json::from_value(
                input
                    .get("declaration")
                    .cloned()
                    .ok_or_else(|| "declaration missing".to_owned())?,
            )
            .map_err(|error| error.to_string())?;
            value(plan_declaration_line(&lines, &declaration))
        }
        "tf.prepareHcl" => match prepare_hcl(text(input)?) {
            None => Ok(Outcome::Undefined),
            Some(hcl) => value(json!({
                "source": hcl.source,
                "masked": hcl.masked,
            })),
        },
        "tf.isHeredocStart" => value(is_heredoc_start(text(input)?, usize_field(input, "index")?)),
        "tf.heredocEnd" => optional(heredoc_end(text(input)?, usize_field(input, "index")?)),
        "tf.lineAt" => value(line_at(text(input)?, usize_field(input, "offset")?)),
        "tf.closingBrace" => optional(closing_brace(
            text(input)?,
            usize_field(input, "openBrace")?,
        )),
        "tf.directBlocks" => match prepare_hcl(text(input)?) {
            None => Ok(Outcome::Undefined),
            Some(hcl) => {
                let start = input
                    .get("start")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(0);
                let end = input
                    .get("end")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(hcl.source.len());
                value(blocks_json(&hcl, start, end))
            }
        },
        "tf.stringAttributes" => match prepare_hcl(text(input)?) {
            None => Ok(Outcome::Undefined),
            Some(hcl) => {
                let start = input
                    .get("start")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(0);
                let end = input
                    .get("end")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(hcl.source.len());
                let attributes: Vec<Value> = string_attributes(&hcl, start, end)
                    .into_iter()
                    .map(|attribute| {
                        json!({
                            "name": attribute.name,
                            "value": attribute.value,
                            "line": attribute.line,
                        })
                    })
                    .collect();
                value(attributes)
            }
        },
        "tf.attributeValues" => match prepare_hcl(text(input)?) {
            None => Ok(Outcome::Undefined),
            Some(hcl) => {
                let start = input
                    .get("start")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(0);
                let end = input
                    .get("end")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize)
                    .unwrap_or(hcl.source.len());
                let attributes: Vec<Value> = attribute_values(&hcl, start, end)
                    .into_iter()
                    .map(|attribute| {
                        json!({
                            "name": attribute.name,
                            "value": attribute.value,
                            "literal": attribute.literal,
                            "line": attribute.line,
                        })
                    })
                    .collect();
                value(attributes)
            }
        },
        "db.terraform" => value(parse_database_terraform(text(input)?)),
        "serverless.template" => value(parse_serverless_template(text(input)?)),
        "serverless.namedFunctions" => value(named_functions(text(input)?)),
        "serverless.yml" => value(parse_serverless_yml(text(input)?)),
        "serverless.app" => value(parse_app_yaml(text(input)?)),
        "serverless.tf" => value(parse_tf(text(input)?)),
        "serverless.code" => {
            let file_name = input
                .get("fileName")
                .and_then(Value::as_str)
                .ok_or_else(|| "fileName missing".to_owned())?;
            result(parse_code(file_name, text(input)?))
        }
        "serverless.candidatePurls" => {
            let identifier = input
                .get("identifier")
                .and_then(Value::as_str)
                .unwrap_or("");
            let platform = input.get("platform").and_then(Value::as_str);
            let stack = input.get("stack").and_then(Value::as_str);
            value(candidate_purls(identifier, platform, stack))
        }
        "detector.inputs" => {
            let name = input
                .get("detector")
                .and_then(Value::as_str)
                .ok_or_else(|| "detector name is missing".to_owned())?;
            match name {
                "kubernetes" => value(KubernetesDetector::inputs()),
                "terraform" => value(TerraformDetector::inputs()),
                "serverless" => value(ServerlessDetector::inputs()),
                "shell" => value(ShellDetector::inputs()),
                "nix-bazel" => value(NixBazelDetector::inputs()),
                _ => Err(format!("unknown detector {name}")),
            }
        }
        "shell.powershell" => value(parse_power_shell(text(input)?)),
        "shell.workflow" => value(parse_workflow(text(input)?)),
        "nix.flake" => value(parse_flake_lock(text(input)?)),
        "nix.bazelVersion" => value(parse_bazel_version(text(input)?)),
        "nix.moduleBazel" => value(parse_module_bazel(text(input)?)),
        "detector" => detector(input),
        _ => Err(format!("unknown infra op {op}")),
    }
}

#[test]
fn replays_infrastructure_parser_recordings() {
    replay(CORPUS, adapter).unwrap();
}

#[cfg(offing_replay_data)]
#[test]
fn default_detectors_match_selected_fixture_rules_with_replay_data() {
    use offing::port::detectors::kubernetes::index::kubernetes_detector_analyze;
    use offing::port::detectors::nix_bazel::nix_bazel_scan;
    use offing::port::detectors::serverless::index::serverless_detector_analyze;
    use offing::port::detectors::shell::index::shell_detector_analyze;
    use offing::port::detectors::terraform::index::terraform_detector_analyze;

    let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures");
    let directory = |name: &str| format!("{fixtures}/{name}");

    let kubernetes_root = directory("kubernetes/positive");
    let context = DetectorContext {
        root: kubernetes_root,
        scanned_at: None,
    };
    let rules = rules_for(&json!({"rulesRef": "kubernetes"})).unwrap();
    assert_eq!(
        kubernetes_detector_analyze(&context).unwrap(),
        kubernetes_detector_analyze_with_rules(&context, &rules).unwrap()
    );

    let serverless_root = directory("serverless/positive");
    let context = DetectorContext {
        root: serverless_root,
        scanned_at: None,
    };
    let rules = rules_for(&json!({"rulesRef": "serverless"})).unwrap();
    assert_eq!(
        serverless_detector_analyze(&context).unwrap(),
        serverless_detector_analyze_with_rules(&context, &rules).unwrap()
    );

    let shell_root = directory("shell/positive");
    let context = DetectorContext {
        root: shell_root,
        scanned_at: None,
    };
    let rules = rules_for(&json!({"rulesRef": "shell"})).unwrap();
    assert_eq!(
        shell_detector_analyze(&context).unwrap(),
        shell_detector_analyze_with_rules(&context, &rules).unwrap()
    );

    let terraform_files = json!({"files": {
        ".terraform-version": "1.12.3\n",
        "main.tf": "terraform {\n  required_version = \"~> 1.12.0\"\n}\n",
        "plan.json": "{\n  \"terraform_version\": \"1.12.3\",\n  \"planned_values\": {\"root_module\": {\"resources\": [{\"address\": \"aws_db_instance.a\", \"type\": \"aws_db_instance\", \"name\": \"a\", \"values\": {\"engine\": \"postgres\", \"engine_version\": \"12.4\"}}]}}\n}\n",
    }});
    let (terraform_directory, terraform_root) = temp_root(&terraform_files).unwrap();
    let context = DetectorContext {
        root: terraform_root,
        scanned_at: None,
    };
    let rules = rules_for(&json!({"rulesRef": "terraform"})).unwrap();
    assert_eq!(
        terraform_detector_analyze(&context).unwrap(),
        terraform_detector_analyze_with_rules(&context, &rules).unwrap()
    );
    let _ = std::fs::remove_dir_all(terraform_directory);

    let nix_files = json!({"files": {
        ".bazelversion": "6.5.0\n",
        "MODULE.bazel": "module(bazel_compatibility = [\"<7.0.0\"])\n",
        "flake.lock": "{\n  \"nodes\": {\"root\": {\"inputs\": {\"nixpkgs\": \"n\"}}, \"n\": {\"original\": {\"type\": \"github\", \"owner\": \"nixos\", \"repo\": \"nixpkgs\", \"ref\": \"nixos-24.11\"}}},\n  \"root\": \"root\",\n  \"version\": 7\n}\n",
    }});
    let (nix_directory, nix_root) = temp_root(&nix_files).unwrap();
    let context = DetectorContext {
        root: nix_root,
        scanned_at: None,
    };
    let rules = rules_for(&json!({"rulesRef": "infrastructure"})).unwrap();
    assert_eq!(
        nix_bazel_scan(&context).unwrap(),
        nix_bazel_scan_with_rules(&context, &rules).unwrap()
    );
    let _ = std::fs::remove_dir_all(nix_directory);
}
