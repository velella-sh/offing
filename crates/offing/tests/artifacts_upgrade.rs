mod artifacts_common;

use std::process::Command;

use artifacts_common::TempDir;
use offing::port::upgrade::direct::{
    FileChange, KeepVariant, RegularFile, UpgradeDriftCollector, UpgradeSeams, plan_upgrade_with,
};
use serde_json::{Value, json};

fn git_add_all(root: &str) {
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
    let status = Command::new("git")
        .args(["add", "-A"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}

fn pin(path: &str, line: f64, raw: &str, kind: &str, release: Option<&str>) -> Value {
    let mut value = json!({
        "path": path,
        "line": line,
        "source": path,
        "raw": raw,
        "kind": kind
    });
    if let Some(release) = release {
        value["release"] = json!(release);
    }
    value
}

fn node_seams(root: &str) -> UpgradeSeams {
    let mut seams = UpgradeSeams::minimal();
    let root_owned = root.to_owned();
    seams.drift = vec![UpgradeDriftCollector {
        runtime: "nodejs".into(),
        collect: Box::new(move |_root| Ok(vec![pin(".nvmrc", 1.0, "24", "pin", Some("24"))])),
        align: None,
    }];
    seams.move_runtime_pins = Box::new(move |_root, _pins, release, _refuse| {
        let target = release.to_owned();
        Ok(vec![FileChange {
            path: ".nvmrc".into(),
            before: "24\n".into(),
            after: format!("{target}\n"),
        }])
    });
    let _ = root_owned;
    seams
}

#[test]
fn name_and_version_validation_happens_before_planning() {
    let root = TempDir::new("upgrade-validate");
    let seams = UpgradeSeams::minimal();
    let error = plan_upgrade_with(&root.text(), "../node", "24", "2026-01-01", &seams).unwrap_err();
    assert_eq!(error.name, "OffingError");
    assert_eq!(error.code.as_deref(), Some("invalid-argument"));
    assert_eq!(
        error.message,
        "That is not a runtime, image or package name."
    );
    let error = plan_upgrade_with(&root.text(), "node", "24;rm", "2026-01-01", &seams).unwrap_err();
    assert!(
        error
            .message
            .contains("That is not a version such as 22, 3.13 or 5.0.0.")
    );
}

#[test]
fn runtime_upgrade_moves_pins_and_adds_lifecycle_warnings() {
    let root = TempDir::new("upgrade-node");
    root.write(".nvmrc", "18\n");
    let mut seams = node_seams(&root.text());
    seams.move_runtime_pins = Box::new(|_root, pins, release, _refuse| {
        assert_eq!(pins[0]["raw"], "24");
        Ok(vec![FileChange {
            path: ".nvmrc".into(),
            before: "18\n".into(),
            after: format!("{release}\n"),
        }])
    });
    let plan = plan_upgrade_with(&root.text(), "node", "24", "2026-01-01", &seams).unwrap();
    assert_eq!(plan.changes.len(), 1);
    assert_eq!(plan.changes[0].path, ".nvmrc");
    assert_eq!(plan.changes[0].after, "24\n");
    assert!(plan.note.is_none());
    assert!(plan.refusals.is_empty());

    let mut eol_seams = node_seams(&root.text());
    eol_seams.move_runtime_pins = Box::new(|_root, _pins, _release, _refuse| {
        Ok(vec![FileChange {
            path: ".nvmrc".into(),
            before: "24\n".into(),
            after: "18\n".into(),
        }])
    });
    let plan = plan_upgrade_with(&root.text(), "nodejs", "18", "2026-01-01", &eol_seams).unwrap();
    assert_eq!(plan.changes[0].after, "18\n");
    assert!(
        plan.warnings
            .join("\n")
            .to_lowercase()
            .contains("end-of-life"),
        "warnings: {:?}",
        plan.warnings
    );
}

#[test]
fn aligned_runtime_rewrites_files_and_keeps_high_floors_refused() {
    let root = TempDir::new("upgrade-align");
    root.write(".java-version", "17\n");
    let mut seams = UpgradeSeams::minimal();
    seams.is_upgrade_runtime = Box::new(|runtime| matches!(runtime, "node" | "python" | "go"));
    seams.drift = vec![UpgradeDriftCollector {
        runtime: "java".into(),
        collect: Box::new(|_| Ok(Vec::new())),
        align: Some(Box::new(|_pin, _line, release| Some(release.to_owned()))),
    }];
    seams.analyze_drift = Box::new(|_root, _runtime| {
        Ok(json!({
            "schemaVersion": "offing.drift.v1",
            "runtimes": [{
                "runtime": "java",
                "pins": [
                    pin(".java-version", 1.0, "17", "pin", Some("17")),
                    pin(".java-version", 2.0, ">=25", "floor", Some("25"))
                ],
                "releases": ["17", "25"],
                "drifted": true,
                "floorConflicts": []
            }]
        }))
    });
    let plan = plan_upgrade_with(&root.text(), "java", "21", "2026-01-01", &seams).unwrap();
    assert_eq!(plan.changes.len(), 1);
    assert_eq!(plan.changes[0].path, ".java-version");
    assert_eq!(plan.changes[0].after, "21\n");
    assert_eq!(plan.refusals.len(), 1);
    assert!(plan.refusals[0].contains("change it by hand"));
}

#[test]
fn image_upgrade_rewrites_from_and_compose_lines_and_refuses_untagged_images() {
    let root = TempDir::new("upgrade-image");
    root.write("Dockerfile", "FROM redis:6-alpine AS cache\nFROM redis\n");
    root.write(
        "compose.yaml",
        "services:\n  cache:\n    image: redis:6.2\n  other:\n    image: nginx:1.20\n",
    );
    git_add_all(&root.text());
    let mut seams = UpgradeSeams::minimal();
    seams.published = Box::new(|repository, tag| {
        repository == "library/redis" && (tag == "8" || tag == "6" || tag == "6.2")
    });
    seams.keep_variant = Box::new(|_repository, release, suffix| {
        Ok(KeepVariant::Tag {
            tag: format!("{release}{suffix}"),
            change: None,
        })
    });
    let plan = plan_upgrade_with(&root.text(), "redis", "8", "2026-01-01", &seams).unwrap();
    let after: Vec<(&str, &str)> = plan
        .changes
        .iter()
        .map(|change| (change.path.as_str(), change.after.as_str()))
        .collect();
    assert_eq!(
        after,
        [
            (
                "compose.yaml",
                "services:\n  cache:\n    image: redis:8\n  other:\n    image: nginx:1.20\n"
            ),
            ("Dockerfile", "FROM redis:8-alpine AS cache\nFROM redis\n")
        ]
    );
    assert_eq!(plan.refusals.len(), 1);
    assert!(plan.refusals[0].contains("without a plain version tag"));
    assert!(plan.warnings.is_empty());
}

#[test]
fn image_upgrade_keeps_or_moves_distro_variants_with_warnings() {
    let root = TempDir::new("upgrade-variants");
    root.write("Dockerfile", "FROM python:3.8-slim-bullseye\n");
    root.write("old.Dockerfile", "FROM python:3.8-slim-buster\n");
    git_add_all(&root.text());
    let mut seams = UpgradeSeams::minimal();
    seams.published = Box::new(|repository, tag| repository == "library/python" && tag == "3.13");
    seams.keep_variant = Box::new(|repository, release, suffix| {
        assert_eq!(repository, "library/python");
        match suffix {
            "-slim-bullseye" => Ok(KeepVariant::Tag {
                tag: format!("{release}-slim-bookworm"),
                change: Some("debian bullseye to bookworm".into()),
            }),
            "-slim-buster" => Ok(KeepVariant::Reason(
                "Ebb lists no published \"3.13\" tag that keeps the \"slim-buster\" variant."
                    .into(),
            )),
            other => Ok(KeepVariant::Tag {
                tag: format!("{release}{other}"),
                change: None,
            }),
        }
    });
    let plan =
        plan_upgrade_with(&root.text(), "image:python", "3.13", "2026-01-01", &seams).unwrap();
    assert_eq!(plan.changes.len(), 1);
    assert_eq!(plan.changes[0].path, "Dockerfile");
    assert_eq!(plan.changes[0].after, "FROM python:3.13-slim-bookworm\n");
    assert!(plan.warnings.join("\n").contains(
        "Dockerfile:1 moves the base image from debian bullseye to bookworm. Build the image before merging."
    ));
    assert!(plan.refusals.join("\n").contains(
        "old.Dockerfile:1 was not rewritten: Ebb lists no published \"3.13\" tag that keeps the \"slim-buster\" variant."
    ));
}

fn package_with_override(manifest: &str, section: &[&str], name: &str, version: &str) -> String {
    let mut value: Value = serde_json::from_str(manifest).unwrap();
    let mut target = &mut value;
    for key in section {
        target = target
            .as_object_mut()
            .unwrap()
            .entry((*key).to_owned())
            .or_insert_with(|| json!({}));
    }
    target
        .as_object_mut()
        .unwrap()
        .insert(name.to_owned(), Value::String(version.to_owned()));
    serde_json::to_string_pretty(&value).unwrap()
}

#[test]
fn package_upgrade_keeps_the_range_operator_and_refreshes_the_lockfile_outside_the_repo() {
    let root = TempDir::new("upgrade-package");
    root.write(
        "package.json",
        "{\n  \"dependencies\": {\n    \"express\": \"^4.17.1\"\n  }\n}\n",
    );
    root.write("package-lock.json", "{}\n");
    git_add_all(&root.text());
    let root_path = root.text();
    let mut seams = UpgradeSeams::minimal();
    seams.with_override = Box::new(package_with_override);
    seams.lockfile_name = Box::new(|_| Some("package-lock.json".into()));
    seams.regular_file = Box::new(|root, name| match name {
        "package.json" => RegularFile::Text(
            std::fs::read_to_string(std::path::Path::new(root).join("package.json")).unwrap(),
        ),
        "package-lock.json" => RegularFile::Text("{}\n".into()),
        other => RegularFile::Reason(format!("{other} is missing or a symlink.")),
    });
    let root_for_run = root_path.clone();
    seams.run = Box::new(move |command, args, cwd| {
        assert_eq!(command, "npm");
        assert_ne!(cwd, root_for_run);
        assert!(args.iter().any(|arg| arg == "--ignore-scripts"));
        std::fs::write(
            std::path::Path::new(cwd).join("package-lock.json"),
            "{\"lockfileVersion\":3}\n",
        )
        .map_err(|error| error.to_string())?;
        Ok(String::new())
    });
    let plan = plan_upgrade_with(&root_path, "express", "5.1.0", "2026-01-01", &seams).unwrap();
    let paths: Vec<&str> = plan
        .changes
        .iter()
        .map(|change| change.path.as_str())
        .collect();
    assert_eq!(paths, ["package-lock.json", "package.json"]);
    assert!(plan.changes[1].after.contains("\"express\": \"^5.1.0\""));
    assert_eq!(
        std::fs::read_to_string(root.path().join("package.json")).unwrap(),
        "{\n  \"dependencies\": {\n    \"express\": \"^4.17.1\"\n  }\n}\n"
    );
}

#[test]
fn package_target_versions_follow_node_semver_validation() {
    let root = TempDir::new("upgrade-semver");
    root.write(
        "package.json",
        "{\n  \"dependencies\": {\n    \"express\": \"^4.17.1\"\n  }\n}\n",
    );
    git_add_all(&root.text());
    let mut seams = UpgradeSeams::minimal();
    seams.with_override = Box::new(package_with_override);

    let invalid =
        plan_upgrade_with(&root.text(), "express", "1.2.3-01", "2026-01-01", &seams).unwrap_err();
    assert!(
        invalid
            .message
            .contains("Give express a full version such as 5.0.0.")
    );

    let too_large = plan_upgrade_with(
        &root.text(),
        "express",
        "9007199254740992.0.0",
        "2026-01-01",
        &seams,
    )
    .unwrap_err();
    assert!(
        too_large
            .message
            .contains("Give express a full version such as 5.0.0.")
    );

    let plan = plan_upgrade_with(
        &root.text(),
        "express",
        "1.2.3+build.5",
        "2026-01-01",
        &seams,
    )
    .unwrap();
    assert_eq!(plan.changes.len(), 1);
    assert!(plan.changes[0].after.contains("\"express\": \"^1.2.3\""));
    assert!(!plan.changes[0].after.contains("build.5"));
}

#[test]
fn bad_package_ranges_and_missing_targets_are_rejected() {
    let root = TempDir::new("upgrade-errors");
    root.write(
        "package.json",
        "{\"dependencies\":{\"express\":\">=4 <5\"}}\n",
    );
    git_add_all(&root.text());
    let mut seams = UpgradeSeams::minimal();
    seams.with_override = Box::new(package_with_override);
    let error =
        plan_upgrade_with(&root.text(), "express", "5.1.0", "2026-01-01", &seams).unwrap_err();
    assert!(
        error
            .message
            .contains("which is not a simple version range")
    );

    let empty = TempDir::new("upgrade-empty");
    empty.write("README.md", "nothing\n");
    git_add_all(&empty.text());
    let error =
        plan_upgrade_with(&empty.text(), "left-pad", "1.0.0", "2026-01-01", &seams).unwrap_err();
    assert!(
        error
            .message
            .contains("Nothing here is a runtime, image or direct npm package named left-pad.")
    );
}
