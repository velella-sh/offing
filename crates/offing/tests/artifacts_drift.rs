mod artifacts_common;

use artifacts_common::{TempDir, repo_fixture};
use offing::port::drift::command::{
    AlignCollector, DriftCommandSeams, collect_alignments, drift_command_with, parse_options,
    render_text,
};
use offing::port::drift::production_claims::{
    claims_in, image_tag, manifest_claims, overridden_images, repository_claims, terraform_claims,
    value_at,
};
use serde_json::{Value, json};

#[test]
fn drift_options_parse_like_the_cli_and_reject_bad_combinations() {
    let defaults = parse_options(&[]).unwrap();
    assert_eq!(defaults.path, ".");
    assert!(!defaults.json && !defaults.check && !defaults.redact);
    let options = parse_options(&[
        "repo".into(),
        "--json".into(),
        "--check".into(),
        "--runtime".into(),
        "nodejs".into(),
        "--align".into(),
        "24".into(),
    ])
    .unwrap();
    assert_eq!(options.path, "repo");
    assert!(options.json && options.check);
    assert_eq!(options.runtime.as_deref(), Some("nodejs"));
    assert_eq!(options.align.as_deref(), Some("24"));

    let error = parse_options(&["--nope".into()]).unwrap_err();
    assert_eq!(error.name, "DriftUsageError");
    assert_eq!(error.message, "Unknown option: --nope");
    assert_eq!(
        parse_options(&["--align".into(), "1.22".into()])
            .unwrap_err()
            .message,
        "--align requires --runtime."
    );
    assert_eq!(
        parse_options(&[
            "--inventory".into(),
            "a.json".into(),
            "--runtime".into(),
            "go".into()
        ])
        .unwrap_err()
        .message,
        "--inventory cannot be combined with --runtime or --align."
    );
    assert_eq!(
        parse_options(&["--redact".into()]).unwrap_err().message,
        "--redact requires --inventory."
    );
    let duplicate = parse_options(&[
        "--runtime".into(),
        "go".into(),
        "--runtime".into(),
        "nodejs".into(),
    ])
    .unwrap();
    assert_eq!(duplicate.runtime.as_deref(), Some("nodejs"));
    assert_eq!(
        parse_options(&["--runtime".into()]).unwrap_err().message,
        "--runtime needs a value."
    );
    assert_eq!(
        parse_options(&["a".into(), "b".into()])
            .unwrap_err()
            .message,
        "Unexpected argument: b"
    );
}

#[test]
fn render_text_formats_every_pin_floor_conflict_and_release() {
    let report = json!({
        "schemaVersion": "offing.drift.v1",
        "runtimes": [{
            "runtime": "nodejs",
            "pins": [
                { "path": "a.txt", "line": 2, "source": "a", "raw": "18", "kind": "pin", "release": "18" },
                { "path": "b.txt", "line": 4, "source": "b", "raw": "20", "kind": "floor", "release": "20" },
                { "path": "c.txt", "line": 1, "source": "c", "raw": "lts/*", "kind": "pin", "unresolved": "a channel" }
            ],
            "releases": ["18", "20"],
            "drifted": true,
            "floorConflicts": [
                { "path": "b.txt", "line": 4, "source": "b", "raw": "20", "release": "20" }
            ]
        }]
    });
    let text = render_text(&report);
    assert_eq!(
        text,
        "nodejs\n  a.txt:2  a  18  (pin, 18)\n  b.txt:4  b  20  (floor, 20)\n  c.txt:1  c  lts/*  (pin, unresolved: a channel)\n  releases: 18, 20\n  DRIFT\n  floor conflict: b.txt:4 b 20 needs 20"
    );
    assert_eq!(
        render_text(&json!({ "runtimes": [] })),
        "No runtime pins found."
    );
}

#[test]
fn alignment_rewrites_matching_lines_and_refuses_the_rest() {
    let temp = TempDir::new("align");
    temp.write(".nvmrc", "18\n");
    let report = json!({
        "runtimes": [{
            "runtime": "nodejs",
            "pins": [
                { "path": ".nvmrc", "line": 1, "source": ".nvmrc", "raw": "18", "kind": "pin", "release": "18" },
                { "path": "missing", "line": 1, "source": "missing", "raw": "18", "kind": "pin", "release": "18" }
            ]
        }]
    });
    let collectors = vec![AlignCollector {
        runtime: "nodejs".into(),
        align: Some(Box::new(|pin, line, release| {
            assert_eq!(line, "18");
            assert_eq!(pin["path"], ".nvmrc");
            Some(release.to_owned())
        })),
    }];
    let (files, refused) = collect_alignments(&temp.text(), &report, "24", &collectors).unwrap();
    assert_eq!(files[".nvmrc"].lines, ["24"]);
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0]["path"], "missing");
}

#[test]
fn drift_command_uses_injected_analysis_production_and_alignment_seams() {
    let temp = TempDir::new("drift-command");
    temp.write(".nvmrc", "18\n");
    let analyze = |_root: &str, runtime: Option<&str>| {
        if runtime == Some("unknown") {
            return Ok(json!({ "schemaVersion": "offing.drift.v1", "runtimes": [] }));
        }
        Ok(json!({
            "schemaVersion": "offing.drift.v1",
            "runtimes": [{
                "runtime": "nodejs",
                "pins": [{ "path": ".nvmrc", "line": 1, "source": ".nvmrc", "raw": "18", "kind": "pin", "release": "18" }],
                "releases": ["18"],
                "drifted": true,
                "floorConflicts": []
            }]
        }))
    };
    let production = |_root: &str, _inventory: &[String]| {
        Ok(json!({
            "schemaVersion": "offing.production-drift.v1",
            "services": [{
                "service": "billing",
                "status": "behind",
                "code": "22",
                "running": "16",
                "gap": { "unit": "major", "distance": 6 }
            }],
            "unrecognized": []
        }))
    };
    let render = |report: &Value| {
        format!(
            "code {}  running {}  behind by {} {}",
            report["services"][0]["code"].as_str().unwrap(),
            report["services"][0]["running"].as_str().unwrap(),
            report["services"][0]["gap"]["distance"],
            report["services"][0]["gap"]["unit"].as_str().unwrap()
        )
    };
    macro_rules! seams {
        ($stdout:expr, $stderr:expr) => {
            DriftCommandSeams {
                collectors: vec![AlignCollector {
                    runtime: "nodejs".into(),
                    align: Some(Box::new(|_, _, release| Some(release.to_owned()))),
                }],
                analyze: &analyze,
                production_drift: &production,
                render_production_drift: &render,
                stdout: $stdout,
                stderr: $stderr,
            }
        };
    }

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = drift_command_with(&["--nope".into()], seams!(&mut out, &mut err)).unwrap();
    assert_eq!(code, 2);
    assert!(
        String::from_utf8(err)
            .unwrap()
            .contains("Usage: offing drift")
    );

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = drift_command_with(
        &[
            temp.text(),
            "--inventory".into(),
            "inv.json".into(),
            "--check".into(),
            "--redact".into(),
        ],
        seams!(&mut out, &mut err),
    )
    .unwrap();
    assert_eq!(code, 1);
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("code 22  running 16  behind by 6 major"));
    assert!(!text.contains("billing"));

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = drift_command_with(
        &[temp.text(), "--runtime".into(), "unknown".into()],
        seams!(&mut out, &mut err),
    )
    .unwrap();
    assert_eq!(code, 2);
    assert!(
        String::from_utf8(err)
            .unwrap()
            .contains("Unknown runtime: unknown")
    );

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = drift_command_with(
        &[
            temp.text(),
            "--runtime".into(),
            "nodejs".into(),
            "--align".into(),
            "24".into(),
        ],
        seams!(&mut out, &mut err),
    )
    .unwrap();
    assert_eq!(code, 0);
    let printed = String::from_utf8(out).unwrap();
    assert!(printed.contains(".nvmrc"));
    assert!(String::from_utf8(err).unwrap().is_empty());
}

#[test]
fn production_claims_read_terraform_cloudformation_and_manifests() {
    let lambda_tf = "resource \"aws_lambda_function\" \"orders\" {\n  function_name = \"orders\"\n  runtime       = \"nodejs22.x\"\n}\n";
    let claims = terraform_claims(lambda_tf, "infra/main.tf");
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].name, "orders");
    assert_eq!(claims[0].subject, "lambda");
    assert_eq!(claims[0].value.as_deref(), Some("nodejs22.x"));
    assert_eq!(claims[0].evidence.path, "infra/main.tf");
    assert_eq!(claims[0].evidence.line, 3);
    assert_eq!(claims[0].evidence.source, "Terraform runtime");

    let eks_tf =
        "resource \"aws_eks_cluster\" \"main\" {\n  name    = \"shop\"\n  version = \"1.31\"\n}\n";
    let claims = terraform_claims(eks_tf, "main.tf");
    assert_eq!(claims[0].name, "shop");
    assert_eq!(claims[0].subject, "eks");
    assert_eq!(claims[0].value.as_deref(), Some("1.31"));

    let template = "Resources:\n  F:\n    Type: AWS::Lambda::Function\n    Properties:\n      FunctionName: worker\n      Runtime: nodejs20.x\n";
    let claims = claims_in(template, "template.yaml");
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].name, "worker");
    assert_eq!(claims[0].subject, "lambda");
    assert_eq!(claims[0].value.as_deref(), Some("nodejs20.x"));
    assert_eq!(claims[0].evidence.line, 6);
    assert_eq!(claims[0].evidence.source, "CloudFormation Runtime");

    let deploy = std::fs::read_to_string(repo_fixture(
        "tests/fixtures/prod-drift/k8s/repo/deploy.yaml",
    ))
    .unwrap();
    let claims = manifest_claims(&deploy, "deploy.yaml");
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].name, "cluster/Deployment/web");
    assert_eq!(claims[0].subject, "library/node");
    assert_eq!(claims[0].value.as_deref(), Some("22-alpine"));
    assert_eq!(claims[0].evidence.source, "Kubernetes manifest image");

    let list = json!({
        "kind": "List",
        "items": [{
            "apiVersion": "apps/v1",
            "kind": "Deployment",
            "metadata": { "name": "web" },
            "spec": { "template": { "spec": { "containers": [{ "image": "node:16" }] } } }
        }]
    });
    assert_eq!(value_at(&list, "/items/0/metadata/name"), "web");
    assert_eq!(
        image_tag(&list, "/items/0/spec/template/spec/containers/0/image").as_deref(),
        Some("16")
    );

    let kustomization = "images:\n  - name: node\n    newTag: '18'\n";
    assert_eq!(overridden_images(kustomization), ["library/node"]);
}

#[test]
fn repository_claims_honor_overrides_and_skip_dependency_directories() {
    let temp = TempDir::new("claims");
    temp.write(
        "deploy.yaml",
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: web\nspec:\n  template:\n    spec:\n      containers:\n        - image: node:22-alpine\n",
    );
    temp.write(
        "kustomization.yaml",
        "images:\n  - name: node\n    newTag: '18'\n",
    );
    temp.write("node_modules/ignored/template.yaml", "Resources: {}\n");
    let claims = repository_claims(&temp.text());
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].name, "cluster/Deployment/web");
    assert_eq!(claims[0].value, None, "kustomization overrides the tag");

    let lambda_root = repo_fixture("tests/fixtures/prod-drift/lambda/repo");
    let claims = repository_claims(&lambda_root);
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].name, "orders");
    assert_eq!(claims[0].evidence.path, "infra/main.tf");
}
