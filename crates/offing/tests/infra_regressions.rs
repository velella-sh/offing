use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::detectors::kubernetes::index::{
    FileKind, KubernetesDetector, candidate_files, kubernetes_detector_scan_with_rules,
};
use offing::port::detectors::kubernetes::parse_manifest::parse_manifest;
use offing::port::detectors::nix_bazel::{NixBazelDetector, nix_bazel_scan_with_rules};
use offing::port::detectors::serverless::index::{
    ServerlessDetector, serverless_detector_scan_with_rules,
};
use offing::port::detectors::serverless::parse_serverless_yml::parse_serverless_yml;
use offing::port::detectors::serverless::parse_tf::parse_tf;
use offing::port::detectors::shell::index::{ShellDetector, shell_detector_scan_with_rules};
use offing::port::detectors::shell::parse_workflow::parse_workflow;
use offing::port::detectors::terraform::hcl::prepare_hcl;
use offing::port::detectors::terraform::index::{
    TerraformDetector, terraform_detector_scan_with_rules,
};
use offing::types::{DetectorContext, DetectorFinding};
use serde_json::{Value, json};

const RULES: &str = include_str!("../../../rust/module-cases/infra-rules.json");
const COVERAGE_FIXTURE: &str =
    include_str!("../../../rust/module-cases/infra-coverage-fixture.json");
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn rules_for(key: &str) -> Vec<Value> {
    let all: Value = serde_json::from_str(RULES).unwrap();
    all.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| panic!("missing rulesRef {key}"))
}

fn temp_root(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let files = files
        .iter()
        .map(|(path, contents)| ((*path).to_owned(), Value::String((*contents).to_owned())))
        .collect();
    temp_root_from_files(name, &files)
}

fn temp_root_from_files(name: &str, files: &serde_json::Map<String, Value>) -> PathBuf {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "offing-infra-regression-{name}-{}-{id}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).unwrap();
    for (path, contents) in files {
        let target = directory.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(target, contents.as_str().unwrap()).unwrap();
    }
    directory
}

fn scan_with(
    scan: fn(
        &DetectorContext,
        &[Value],
    ) -> offing::port::required::CoreResult<Vec<DetectorFinding>>,
    directory: &Path,
    rules_ref: &str,
) -> Vec<DetectorFinding> {
    let context = DetectorContext {
        root: directory.to_string_lossy().into_owned(),
        scanned_at: None,
    };
    scan(&context, &rules_for(rules_ref)).unwrap()
}

#[test]
fn yaml_str_tags_parse_kubernetes_shell_and_serverless() {
    let cron = "apiVersion: !!str batch/v1beta1\nkind: CronJob\n";
    let kind = "apiVersion: batch/v1beta1\nkind: !!str CronJob\n";
    assert_eq!(
        serde_json::to_value(parse_manifest(cron)).unwrap(),
        json!([{
            "kind": "api",
            "value": "batch/v1beta1",
            "group": "batch",
            "version": "v1beta1",
            "resource": "CronJob",
            "line": 1,
            "kindLine": 2
        }])
    );
    assert_eq!(
        serde_json::to_value(parse_manifest(kind)).unwrap(),
        json!([{
            "kind": "api",
            "value": "batch/v1beta1",
            "group": "batch",
            "version": "v1beta1",
            "resource": "CronJob",
            "line": 1,
            "kindLine": 2
        }])
    );
    assert_eq!(
        serde_json::to_value(parse_manifest(
            "apiVersion: !foo batch/v1beta1\nkind: CronJob\n"
        ))
        .unwrap(),
        json!([{
            "kind": "api",
            "value": "batch/v1beta1",
            "group": "batch",
            "version": "v1beta1",
            "resource": "CronJob",
            "line": 1,
            "kindLine": 2
        }])
    );
    assert_eq!(
        serde_json::to_value(parse_workflow(
            "jobs:\n  test:\n    steps:\n      - shell: !!str bash\n        run: echo hi\n"
        ))
        .unwrap(),
        json!([{"kind": "shell", "value": "bash", "line": 4}])
    );
    assert_eq!(
        serde_json::to_value(parse_serverless_yml(
            "provider:\n  runtime: !!str nodejs12.x\n"
        ))
        .unwrap(),
        json!([{"value": "nodejs12.x", "line": 2}])
    );
    assert_eq!(
        serde_json::to_value(parse_serverless_yml(
            "provider:\n  runtime: !foo nodejs12.x\n"
        ))
        .unwrap(),
        json!([])
    );
}

#[test]
fn kubernetes_detector_reports_tagged_cronjob_at_line_one() {
    for (name, contents) in [
        (
            "cron.yaml",
            "apiVersion: !!str batch/v1beta1\nkind: CronJob\n",
        ),
        (
            "cron.yaml",
            "apiVersion: batch/v1beta1\nkind: !!str CronJob\n",
        ),
    ] {
        let directory = temp_root("kube-tag", &[(name, contents)]);
        let findings = scan_with(
            kubernetes_detector_scan_with_rules,
            &directory,
            "kubernetes",
        );
        let _ = fs::remove_dir_all(&directory);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].id,
            "kubernetes.batch.cronjob.v1beta1.removed:cron.yaml:1"
        );
        assert_eq!(findings[0].location.path, name);
        assert_eq!(findings[0].location.line, Some(1.0));
    }
}

#[test]
fn serverless_detector_reports_tagged_provider_runtime() {
    let directory = temp_root(
        "serverless-tag",
        &[("serverless.yml", "provider:\n  runtime: !!str nodejs12.x\n")],
    );
    let findings = scan_with(
        serverless_detector_scan_with_rules,
        &directory,
        "serverless",
    );
    let _ = fs::remove_dir_all(&directory);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].id,
        "serverless.aws-lambda.nodejs12.x:serverless.yml:2"
    );
    assert_eq!(findings[0].location.line, Some(2.0));
}

#[test]
fn serverless_tf_utf16_long_comment_line_finds_runtime() {
    let contents = format!(
        "resource \"aws_lambda_function\" \"main\" {{\n/* {} */ runtime = \"nodejs12.x\"\n}}\n",
        "é".repeat(2050)
    );
    let declarations = parse_tf(&contents);
    assert_eq!(
        serde_json::to_value(&declarations).unwrap(),
        json!([{"value": "nodejs12.x", "line": 2, "platform": "aws"}])
    );

    let directory = temp_root("serverless-long", &[("main.tf", &contents)]);
    let findings = scan_with(
        serverless_detector_scan_with_rules,
        &directory,
        "serverless",
    );
    let _ = fs::remove_dir_all(&directory);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].id, "serverless.aws-lambda.nodejs12.x:main.tf:2");
    assert_eq!(findings[0].location.line, Some(2.0));
}

#[test]
fn prepare_hcl_masks_utf16_code_units() {
    let hcl = prepare_hcl("# é😀\n").unwrap();
    assert_eq!(hcl.source, "# é😀\n");
    assert_eq!(hcl.masked, "     \n");

    let hcl = prepare_hcl("a = \"é😀\"\nb = 2\n").unwrap();
    assert_eq!(hcl.source, "a = \"é😀\"\nb = 2\n");
    assert_eq!(hcl.masked, "a = \"   \"\nb = 2\n");
}

#[test]
fn detector_inputs_match_the_oracle_contract() {
    assert_eq!(
        serde_json::to_value(KubernetesDetector::inputs()).unwrap(),
        json!({"fileNames": ["Kustomization", "Chart.yaml"], "extensions": [".yaml", ".yml", ".gotmpl"]})
    );
    assert_eq!(
        serde_json::to_value(TerraformDetector::inputs()).unwrap(),
        json!({
            "fileNames": [".terraform-version", ".tool-versions", "mise.toml", ".mise.toml", ".terraform.lock.hcl", "*plan*.json", "*.tfplan.json"],
            "extensions": [".tf"]
        })
    );
    assert_eq!(
        serde_json::to_value(ServerlessDetector::inputs()).unwrap(),
        json!({
            "fileNames": ["template.yaml", "template.yml", "serverless.yml", "app.yaml"],
            "extensions": [".tf", ".ts", ".js", ".mts", ".cts", ".mjs", ".cjs", ".py"]
        })
    );
    assert_eq!(
        serde_json::to_value(ShellDetector::inputs()).unwrap(),
        json!({"extensions": [".ps1", ".psm1", ".psd1"], "directories": [".github/workflows"]})
    );
    assert_eq!(
        serde_json::to_value(NixBazelDetector::inputs()).unwrap(),
        json!({"fileNames": ["flake.lock", ".bazelversion", "MODULE.bazel"]})
    );
}

#[test]
fn kubernetes_candidate_files_cover_included_and_ignored_boundaries() {
    let positive = "apiVersion: batch/v1beta1\nkind: CronJob\n";
    let directory = temp_root(
        "kube-candidates",
        &[
            ("cron.yaml", positive),
            ("kustomization.yaml", "resources:\n  - cron.yaml\n"),
            ("helmfile.yaml", "repositories: []\nreleases: []\n"),
            ("helmfile.yaml.gotmpl", "repositories: []\n"),
            ("dir.with.dot/values.yml", positive),
            ("not-yaml.txt", positive),
            ("node_modules/pkg/ignored.yaml", positive),
            ("fixtures/ignored.yaml", positive),
            ("testdata/ignored.yaml", positive),
            (".git/ignored.yaml", positive),
            (
                "chart/Chart.yaml",
                "apiVersion: v2\nname: demo\nversion: 0.1.0\n",
            ),
            ("chart/Chart.lock", "dependencies: []\n"),
            ("chart/values.yaml", positive),
            ("chart/templates/deploy.yaml", positive),
            ("chart/templates/sub/nested.yaml", positive),
            (
                "chart/charts/sub/Chart.yaml",
                "apiVersion: v2\nname: sub\nversion: 0.1.0\n",
            ),
            ("chart/charts/sub/templates/bad.yaml", positive),
            ("plain/readme.md", "hello\n"),
        ],
    );
    let root = directory.to_string_lossy().into_owned();
    let actual: Vec<Value> = candidate_files(&root)
        .into_iter()
        .map(|candidate| {
            let relative = std::path::Path::new(&candidate.file)
                .strip_prefix(&directory)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let kind = match candidate.kind {
                FileKind::Manifest => "manifest",
                FileKind::Template => "template",
                FileKind::Kustomization => "kustomization",
                FileKind::Chart => "chart",
            };
            json!({"file": relative, "kind": kind})
        })
        .collect();
    let _ = fs::remove_dir_all(&directory);
    assert_eq!(
        actual,
        vec![
            json!({"file": "chart/Chart.yaml", "kind": "chart"}),
            json!({"file": "chart/templates/deploy.yaml", "kind": "template"}),
            json!({"file": "chart/values.yaml", "kind": "manifest"}),
            json!({"file": "cron.yaml", "kind": "manifest"}),
            json!({"file": "dir.with.dot/values.yml", "kind": "manifest"}),
            json!({"file": "helmfile.yaml", "kind": "manifest"}),
            json!({"file": "helmfile.yaml.gotmpl", "kind": "manifest"}),
            json!({"file": "kustomization.yaml", "kind": "kustomization"}),
        ]
    );
}

#[test]
fn detector_scans_cover_positive_ignored_and_empty_results() {
    let cron = "apiVersion: batch/v1beta1\nkind: CronJob\n";
    let long_tf = format!(
        "resource \"aws_lambda_function\" \"main\" {{\n/* {} */ runtime = \"nodejs12.x\"\n}}\n",
        "é".repeat(2050)
    );
    let old_ps = "#Requires -Version 7.2\n";
    let old_yaml = "jobs:\n  test:\n    container:\n      image: mcr.microsoft.com/powershell:7.4-ubuntu-22.04\n";
    let old_tf = "resource \"aws_lambda_function\" \"x\" {\n  runtime = \"nodejs12.x\"\n}\n";

    let kubernetes = temp_root(
        "coverage-kube",
        &[
            ("cron.yaml", cron),
            ("ok.yaml", "apiVersion: v1\nkind: ConfigMap\n"),
            ("node_modules/pkg/cron.yaml", cron),
            ("fixtures/cron.yaml", cron),
        ],
    );
    let findings = scan_with(
        kubernetes_detector_scan_with_rules,
        &kubernetes,
        "kubernetes",
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].location.path, "cron.yaml");
    let _ = fs::remove_dir_all(kubernetes);

    let kubernetes = temp_root(
        "coverage-kube-empty",
        &[
            ("ok.yaml", "apiVersion: v1\nkind: ConfigMap\n"),
            ("node_modules/cron.yaml", cron),
        ],
    );
    let findings = scan_with(
        kubernetes_detector_scan_with_rules,
        &kubernetes,
        "kubernetes",
    );
    assert!(findings.is_empty());
    let _ = fs::remove_dir_all(kubernetes);

    let serverless = temp_root(
        "coverage-serverless",
        &[
            ("main.tf", &long_tf),
            ("serverless.yml", "provider:\n  runtime: nodejs12.x\n"),
            (
                "node_modules/pkg/serverless.yml",
                "provider:\n  runtime: nodejs12.x\n",
            ),
            ("fixtures/ignored.tf", old_tf),
        ],
    );
    let findings = scan_with(
        serverless_detector_scan_with_rules,
        &serverless,
        "serverless",
    );
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0].location.path, "main.tf");
    assert_eq!(findings[1].location.path, "serverless.yml");
    let _ = fs::remove_dir_all(serverless);

    let serverless = temp_root(
        "coverage-serverless-empty",
        &[
            ("serverless.yml", "service: ok\n"),
            (
                "node_modules/pkg/serverless.yml",
                "provider:\n  runtime: nodejs12.x\n",
            ),
            ("fixtures/ignored.tf", old_tf),
        ],
    );
    let findings = scan_with(
        serverless_detector_scan_with_rules,
        &serverless,
        "serverless",
    );
    assert!(findings.is_empty());
    let _ = fs::remove_dir_all(serverless);

    let shell = temp_root(
        "coverage-shell",
        &[
            (".github/workflows/ci.yml", old_yaml),
            ("scripts/old.ps1", old_ps),
            (
                ".github/workflows/noop.yml",
                "jobs:\n  test:\n    steps:\n      - shell: !!str bash\n",
            ),
            ("node_modules/pkg/old.ps1", old_ps),
            (".github/workflows/sub/ignored.yml", old_yaml),
            ("run.yml", old_yaml),
        ],
    );
    let findings = scan_with(shell_detector_scan_with_rules, &shell, "shell");
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0].location.path, ".github/workflows/ci.yml");
    assert_eq!(findings[1].location.path, "scripts/old.ps1");
    let _ = fs::remove_dir_all(shell);

    let shell = temp_root(
        "coverage-shell-empty",
        &[
            (
                ".github/workflows/noop.yml",
                "jobs:\n  test:\n    steps:\n      - shell: !!str bash\n",
            ),
            ("scripts/noop.ps1", "Write-Host ok\n"),
            ("node_modules/pkg/old.ps1", old_ps),
        ],
    );
    let findings = scan_with(shell_detector_scan_with_rules, &shell, "shell");
    assert!(findings.is_empty());
    let _ = fs::remove_dir_all(shell);

    let terraform = temp_root(
        "coverage-terraform",
        &[
            (".terraform-version", "1.12.3\n"),
            ("main.tf", "resource \"null_resource\" \"ok\" {}\n"),
            ("node_modules/pkg/.terraform-version", "1.12.3\n"),
            (
                "fixtures/ignored.tf",
                "terraform { required_version = \"1.12.3\" }\n",
            ),
        ],
    );
    let findings = scan_with(terraform_detector_scan_with_rules, &terraform, "terraform");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].location.path, ".terraform-version");
    let _ = fs::remove_dir_all(terraform);

    let terraform = temp_root(
        "coverage-terraform-empty",
        &[
            (".terraform-version", "unknown-version\n"),
            ("ok.tf", "resource \"null_resource\" \"ok\" {}\n"),
            ("node_modules/pkg/.terraform-version", "1.12.3\n"),
        ],
    );
    let findings = scan_with(terraform_detector_scan_with_rules, &terraform, "terraform");
    assert!(findings.is_empty());
    let _ = fs::remove_dir_all(terraform);

    let nix = temp_root(
        "coverage-nix",
        &[
            (".bazelversion", "7.0.0\n"),
            ("MODULE.bazel", "module(name = \"ok\")\n"),
            ("node_modules/pkg/.bazelversion", "7.0.0\n"),
            ("fixtures/ignored/flake.lock", "{}\n"),
        ],
    );
    let findings = scan_with(nix_bazel_scan_with_rules, &nix, "infrastructure");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].location.path, ".bazelversion");
    let _ = fs::remove_dir_all(nix);

    let nix = temp_root(
        "coverage-nix-empty",
        &[
            (".bazelversion", "not-a-version\n"),
            ("MODULE.bazel", "module(name = \"ok\")\n"),
            ("node_modules/pkg/.bazelversion", "7.0.0\n"),
        ],
    );
    let findings = scan_with(nix_bazel_scan_with_rules, &nix, "infrastructure");
    assert!(findings.is_empty());
    let _ = fs::remove_dir_all(nix);
}

#[test]
fn coverage_handoff_fixture_matches_package_detectors() {
    let fixture: Value = serde_json::from_str(COVERAGE_FIXTURE).unwrap();
    for name in ["positive", "empty"] {
        let entry = &fixture["fixtures"][name];
        let directory = temp_root_from_files(
            &format!("coverage-handoff-{name}"),
            entry["files"].as_object().unwrap(),
        );
        let mut ids = Vec::new();
        for (scan, rules_ref) in [
            (
                kubernetes_detector_scan_with_rules
                    as fn(
                        &DetectorContext,
                        &[Value],
                    )
                        -> offing::port::required::CoreResult<Vec<DetectorFinding>>,
                "kubernetes",
            ),
            (terraform_detector_scan_with_rules, "terraform"),
            (serverless_detector_scan_with_rules, "serverless"),
            (shell_detector_scan_with_rules, "shell"),
            (nix_bazel_scan_with_rules, "infrastructure"),
        ] {
            ids.extend(
                scan_with(scan, &directory, rules_ref)
                    .into_iter()
                    .map(|finding| finding.id),
            );
        }
        ids.sort();
        let expected: Vec<String> =
            serde_json::from_value(entry["expectedPackageFindings"].clone()).unwrap();
        let _ = fs::remove_dir_all(&directory);
        assert_eq!(ids, expected, "fixture {name}");
    }
}

#[test]
fn yaml_tag_scanner_preserves_quotes_block_scalars_and_key_tags() {
    let cron = json!([{
        "kind": "api",
        "value": "batch/v1beta1",
        "group": "batch",
        "version": "v1beta1",
        "resource": "CronJob",
        "line": 3,
        "kindLine": 4
    }]);
    for text in [
        "note: \"line \\\n  continued\"\napiVersion: batch/v1beta1\nkind: CronJob\n",
        "description: &a |\n  !<x\napiVersion: batch/v1beta1\nkind: CronJob\n",
        "description: !!str &a |\n  !tag\napiVersion: batch/v1beta1\nkind: CronJob\n",
        "\"a:b\": |\n  !<x\napiVersion: batch/v1beta1\nkind: CronJob\n",
    ] {
        assert_eq!(serde_json::to_value(parse_manifest(text)).unwrap(), cron);
    }
    for (text, line, kind_line) in [
        (
            "name: don't\napiVersion: !!str batch/v1beta1\nkind: CronJob\n",
            2,
            3,
        ),
        ("!!str apiVersion: batch/v1beta1\nkind: CronJob\n", 1, 2),
        ("apiVersion: v1\n!!str kind: Pod\n", 1, 2),
    ] {
        let parsed = serde_json::to_value(parse_manifest(text)).unwrap();
        assert_eq!(parsed[0]["line"], line);
        assert_eq!(parsed[0]["kindLine"], kind_line);
    }
    assert_eq!(
        serde_json::to_value(parse_workflow(
            "name: build's ok\njobs:\n  test:\n    steps:\n      - shell: !!str bash\n"
        ))
        .unwrap(),
        json!([{"kind": "shell", "value": "bash", "line": 5}])
    );
    assert_eq!(
        serde_json::to_value(parse_workflow(
            "jobs:\n  test:\n    steps:\n      - name: x\n        shell: !!str bash\n        run: echo hi\n"
        ))
        .unwrap(),
        json!([{"kind": "shell", "value": "bash", "line": 5}])
    );
    let list = "apiVersion: v1\nkind: List\nitems:\n  - name: x\n    apiVersion: !!str batch/v1beta1\n    kind: CronJob\n";
    assert_eq!(
        serde_json::to_value(parse_manifest(list)).unwrap(),
        json!([
            {
                "kind": "api",
                "value": "v1",
                "group": "",
                "version": "v1",
                "resource": "List",
                "line": 1,
                "kindLine": 2
            },
            {
                "kind": "api",
                "value": "batch/v1beta1",
                "group": "batch",
                "version": "v1beta1",
                "resource": "CronJob",
                "line": 5,
                "kindLine": 6
            }
        ])
    );
    assert_eq!(
        serde_json::to_value(parse_serverless_yml(
            "service: don't\nprovider:\n  runtime: !!str nodejs12.x\n"
        ))
        .unwrap(),
        json!([{"value": "nodejs12.x", "line": 3}])
    );
    assert_eq!(
        serde_json::to_value(parse_serverless_yml(
            "provider:\n  runtime: !!int nodejs12.x\n"
        ))
        .unwrap(),
        json!([])
    );
}
