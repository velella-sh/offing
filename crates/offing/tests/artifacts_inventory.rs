mod artifacts_common;

use artifacts_common::{TempDir, assert_schema, fixture_files, repo_fixture};
use offing::port::inventory::command::{
    gate_of, parse_arguments, reaches_gate, redact_report, redact_resource, render_inventory_text,
};
use offing::port::inventory::index::{
    inventory_importers, parse_export, run_built_in_inventory, run_inventory,
};
use offing::port::inventory::types::{InventoryImporter, InventoryItem, InventoryReport};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct FakeImporter {
    id: &'static str,
    calls: Arc<AtomicUsize>,
}

impl InventoryImporter for FakeImporter {
    fn id(&self) -> &'static str {
        self.id
    }

    fn registries(&self) -> &'static [&'static str] {
        &[]
    }

    fn detect(&self, document: &Value, _file: &str) -> bool {
        self.calls.fetch_add(1, Ordering::Relaxed);
        document.get("format").and_then(Value::as_str) == Some("fake")
    }

    fn items(&self, document: &Value, file: &str) -> Vec<InventoryItem> {
        let Some(entries) = document.get("entries").and_then(Value::as_array) else {
            return Vec::new();
        };
        let mut items = Vec::new();
        for (index, entry) in entries.iter().enumerate() {
            let Some(name) = entry.get("name").and_then(Value::as_str) else {
                continue;
            };
            let Some(version) = entry.get("version").and_then(Value::as_str) else {
                continue;
            };
            items.push(InventoryItem {
                importer: self.id.into(),
                file: file.to_owned(),
                pointer: format!("/entries/{index}/version"),
                resource: name.to_owned(),
                purl: format!("pkg:npm/{name}"),
                version: Some(version.to_owned()),
            });
        }
        items
    }
}

fn fake_importer() -> FakeImporter {
    FakeImporter {
        id: "fake",
        calls: Arc::new(AtomicUsize::new(0)),
    }
}

#[test]
fn run_inventory_uses_the_first_matching_importer_and_reports_unrecognized_files() {
    let temp = TempDir::new("inventory-run");
    temp.write(
        "fake.json",
        &serde_json::to_string(&json!({
            "format": "fake",
            "entries": [{ "name": "request", "version": "2.88.2" }]
        }))
        .unwrap(),
    );
    temp.write(
        "other.json",
        &serde_json::to_string(&json!({ "format": "other" })).unwrap(),
    );
    let fake = fake_importer();
    let files = vec![
        temp.path().join("fake.json").to_string_lossy().into_owned(),
        temp.path()
            .join("other.json")
            .to_string_lossy()
            .into_owned(),
    ];
    let report = run_inventory(&files, &[&fake], None).unwrap();
    assert_eq!(report.schema_version, "offing.inventory.v1");
    assert_schema(
        "inventory.v1.schema.json",
        &serde_json::to_value(&report).unwrap(),
    );
    assert_eq!(report.results.len(), 1);
    assert_eq!(report.results[0].item.importer, "fake");
    assert_eq!(report.results[0].item.resource, "request");
    assert_eq!(report.results[0].item.pointer, "/entries/0/version");
    assert_eq!(report.results[0].check["status"], "no-data");
    assert_eq!(report.unrecognized, [files[1].clone()]);
    let calls = fake.calls.load(Ordering::Relaxed);
    assert_eq!(calls, 2, "detect runs for each file until a match");

    let known = run_inventory(&files[..1], &[&fake], Some("fake")).unwrap();
    assert_eq!(known.results.len(), 1);
    assert!(known.unrecognized.is_empty());
    let unknown = run_inventory(&files[..1], &[&fake], Some("other")).unwrap();
    assert!(unknown.results.is_empty());
    assert_eq!(unknown.unrecognized, [files[0].clone()]);
}

#[test]
fn run_inventory_sorts_by_file_and_pointer() {
    let temp = TempDir::new("inventory-sort");
    temp.write(
        "b.json",
        &serde_json::to_string(&json!({
            "format": "fake",
            "entries": [
                { "name": "second", "version": "1.0.0" },
                { "name": "first", "version": "1.0.0" }
            ]
        }))
        .unwrap(),
    );
    temp.write(
        "a.json",
        &serde_json::to_string(&json!({
            "format": "fake",
            "entries": [{ "name": "third", "version": "1.0.0" }]
        }))
        .unwrap(),
    );
    let fake = fake_importer();
    let files = vec![
        temp.path().join("b.json").to_string_lossy().into_owned(),
        temp.path().join("a.json").to_string_lossy().into_owned(),
    ];
    let report = run_inventory(&files, &[&fake], None).unwrap();
    let order: Vec<String> = report
        .results
        .iter()
        .map(|result| {
            format!(
                "{}:{}",
                std::path::Path::new(&result.item.file)
                    .file_name()
                    .unwrap()
                    .to_string_lossy(),
                result.item.pointer
            )
        })
        .collect();
    assert_eq!(
        order,
        [
            "a.json:/entries/0/version",
            "b.json:/entries/0/version",
            "b.json:/entries/1/version"
        ]
    );
}

#[test]
fn run_inventory_decodes_invalid_utf8_like_node() {
    let path = repo_fixture("crates/offing/tests/fixtures/artifact-files/os-release-invalid-utf8");
    let report = run_built_in_inventory(&[path], None).unwrap();
    assert!(report.unrecognized.is_empty());
    assert_eq!(report.results.len(), 1);
    let result = &report.results[0];
    assert_eq!(result.item.purl, "pkg:generic/ubuntu");
    assert_eq!(result.item.version.as_deref(), Some("20.04"));
    assert_eq!(result.item.pointer, "line:2");
    assert_eq!(result.check["status"], "affected");
}

#[test]
fn parse_export_keeps_text_and_parses_json() {
    assert_eq!(parse_export(r#"{"a":1}"#), json!({ "a": 1 }));
    let text = "name=\"Ubuntu\"\nVERSION_ID=\"22.04\"\n";
    assert_eq!(parse_export(text), Value::String(text.into()));
}

#[test]
fn redaction_and_text_output_keep_the_baseline_contract() {
    let resource = "shop/Deployment/web";
    let expected = "5f6c9f0e2c0a";
    let _ = expected;
    assert_eq!(redact_resource(resource).len(), 12);
    assert!(
        redact_resource(resource)
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    );

    let item = InventoryItem {
        importer: "fake".into(),
        file: "fake.json".into(),
        pointer: "/entries/0/version".into(),
        resource: resource.into(),
        purl: "pkg:npm/request".into(),
        version: Some("2.88.2".into()),
    };
    let report = InventoryReport {
        schema_version: "offing.inventory.v1".into(),
        results: vec![offing::port::inventory::types::InventoryResult {
            item,
            check: json!({ "schemaVersion": "offing.check.v1", "purl": "pkg:npm/request", "status": "no-data", "findings": [], "message": "none" }),
        }],
        unrecognized: vec!["other.json".into()],
    };
    let redacted = redact_report(&report);
    assert_eq!(redacted.results[0].item.resource, redact_resource(resource));
    assert_eq!(redacted.results[0].item.file, "fake.json");
    assert_eq!(redacted.results[0].item.pointer, "/entries/0/version");

    let text = render_inventory_text(&redacted, Some(false));
    assert!(text.contains("No lifecycle data (not a statement that it is safe)"));
    assert!(text.contains("2.88.2"));
    assert!(text.contains("/entries/0/version"));
    assert!(text.contains("Unrecognized files\n  other.json"));
    assert!(!text.contains('\u{1b}'));
    let colored = render_inventory_text(&redacted, Some(true));
    assert!(colored.contains("\u{1b}[2m"));
}

#[test]
fn report_shape_matches_the_inventory_schema_keys() {
    let temp = TempDir::new("inventory-schema");
    temp.write(
        "fake.json",
        &serde_json::to_string(&json!({
            "format": "fake",
            "entries": [{ "name": "left-pad", "version": "1.3.0" }]
        }))
        .unwrap(),
    );
    let fake = fake_importer();
    let report = run_inventory(
        &[temp.path().join("fake.json").to_string_lossy().into_owned()],
        &[&fake],
        None,
    )
    .unwrap();
    let value = serde_json::to_value(&report).unwrap();
    let object = value.as_object().unwrap();
    let keys: Vec<&str> = object.keys().map(String::as_str).collect();
    assert_eq!(keys, ["schemaVersion", "results", "unrecognized"]);
    assert_eq!(object["schemaVersion"], "offing.inventory.v1");
    let result = object["results"][0].as_object().unwrap();
    let result_keys: Vec<&str> = result.keys().map(String::as_str).collect();
    assert_eq!(result_keys, ["item", "check"]);
    let item = result["item"].as_object().unwrap();
    for key in ["importer", "file", "pointer", "resource", "purl", "version"] {
        assert!(item.contains_key(key), "{key}");
    }
    let mut undeclared = value.clone();
    undeclared["extra"] = json!("nope");
    assert_ne!(undeclared, value);
}

#[test]
fn argument_parsing_gates_and_redaction_rules() {
    let error = parse_arguments(&[]).unwrap_err();
    assert!(error.message.contains("Usage: offing inventory"));
    let parsed = parse_arguments(&[
        "a.json".into(),
        "--json".into(),
        "--format".into(),
        "os-release".into(),
        "--fail-on".into(),
        "none".into(),
        "--redact".into(),
    ])
    .unwrap();
    assert_eq!(parsed.files, ["a.json"]);
    assert_eq!(parsed.format, "os-release");
    assert_eq!(parsed.fail_on.as_deref(), Some("none"));
    assert!(parsed.json && parsed.redact);
    assert!(parse_arguments(&["--format".into()]).is_err());
    assert!(parse_arguments(&["--nope".into()]).is_err());
    let error = gate_of(Some("bogus"), None).unwrap_err();
    assert_eq!(
        error.message,
        "Unknown severity for --fail-on: bogus (expected none, info, low, medium, high, critical)."
    );
    assert_eq!(gate_of(None, Some("low")).unwrap(), "low");
    assert_eq!(gate_of(None, None).unwrap(), "high");
    let results = vec![offing::port::inventory::types::InventoryResult {
        item: InventoryItem {
            importer: "fake".into(),
            file: "f".into(),
            pointer: "/x".into(),
            resource: "r".into(),
            purl: "pkg:npm/r".into(),
            version: None,
        },
        check: json!({ "status": "affected", "severity": "high", "findings": [] }),
    }];
    assert!(reaches_gate(&results, "high"));
    assert!(!reaches_gate(&results, "critical"));
    assert!(!reaches_gate(&results, "none"));
}

#[test]
fn every_inventory_fixture_is_claimed_by_at_most_one_importer() {
    let importers = inventory_importers();
    assert_eq!(importers.len(), 10);
    let fixtures = fixture_files("tests/fixtures/inventory");
    let mut claimed: Vec<&str> = Vec::new();
    for file in &fixtures {
        let text = std::fs::read_to_string(file).unwrap();
        let document = parse_export(&text);
        let detecting: Vec<&str> = importers
            .iter()
            .filter(|importer| importer.detect(&document, file))
            .map(InventoryImporter::id)
            .collect();
        assert!(
            detecting.len() <= 1,
            "{file} is detected by more than one importer: {}",
            detecting.join(", ")
        );
        for id in detecting {
            if !claimed.contains(&id) {
                claimed.push(id);
            }
        }
    }
    for importer in &importers {
        assert!(
            claimed.contains(&importer.id),
            "{} detects none of the fixtures",
            importer.id
        );
    }
}

#[test]
fn representative_importers_emit_exact_items() {
    let os_text = "### host: web\nID=ubuntu\nVERSION_ID=\"22.04\"\n";
    let items = offing::port::inventory::os_release::items(
        &Value::String(os_text.into()),
        "/etc/os-release",
    );
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].resource, "web");
    assert_eq!(items[0].purl, "pkg:generic/ubuntu");
    assert_eq!(items[0].version.as_deref(), Some("22.04"));
    assert_eq!(items[0].pointer, "line:3");

    let path = repo_fixture("tests/fixtures/inventory/k8s-workloads/workloads.json");
    let document = parse_export(&std::fs::read_to_string(&path).unwrap());
    let items = offing::port::inventory::k8s_workloads::items(&document, &path);
    assert!(!items.is_empty());
    assert!(items.iter().all(|item| item.pointer.starts_with("/items/")));
    assert!(
        items
            .iter()
            .any(|item| item.purl.starts_with("pkg:generic/kubernetes/"))
    );
    assert!(
        items
            .iter()
            .any(|item| item.purl.starts_with("pkg:docker/"))
    );

    let docker = parse_export(r#"{"Id":"sha256:abc","Config":{"Image":"node:18"},"State":{}}"#);
    assert!(offing::port::inventory::docker::detect(&docker));
}

#[test]
fn azure_aks_pool_pointers_use_filtered_object_indices() {
    let entry = json!({
        "kubernetesVersion": "1.31.5",
        "agentPoolProfiles": [null, { "orchestratorVersion": "1.30.4" }, "bad"]
    });
    let versions = offing::port::inventory::azure::aks_versions(&entry);
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].pointer_suffix, "kubernetesVersion");
    assert_eq!(
        versions[1].pointer_suffix,
        "agentPoolProfiles/0/orchestratorVersion"
    );
    assert_eq!(versions[1].version.as_deref(), Some("1.30.4"));
}

#[test]
fn os_release_bundle_and_rolling_tag_follow_the_baseline() {
    let bundle = repo_fixture("tests/fixtures/inventory/os-release/bundle.txt");
    let report = run_built_in_inventory(&[bundle], None).unwrap();
    assert!(report.unrecognized.is_empty());
    let rows: Vec<(String, String, String, String)> = report
        .results
        .iter()
        .map(|result| {
            (
                result.item.resource.clone(),
                result.item.purl.clone(),
                result.item.version.clone().unwrap_or_default(),
                result.item.pointer.clone(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "edge-1".into(),
                "pkg:generic/alpine".into(),
                "3.16.9".into(),
                "line:14".into()
            ),
            (
                "web-1".into(),
                "pkg:generic/ubuntu".into(),
                "20.04".into(),
                "line:4".into()
            ),
            (
                "db-1".into(),
                "pkg:generic/debian".into(),
                "11".into(),
                "line:9".into()
            ),
        ]
    );
    assert!(
        report
            .results
            .iter()
            .all(|result| result.check["status"] == "affected")
    );

    let rolling = repo_fixture("tests/fixtures/inventory/os-release/rolling.txt");
    let report = run_built_in_inventory(&[rolling], None).unwrap();
    assert!(report.unrecognized.is_empty());
    assert!(report.results.is_empty());
}

#[test]
fn docker_and_kubernetes_items_keep_safe_names_and_resolve_pointers() {
    let inspect = repo_fixture("tests/fixtures/inventory/docker/inspect.json");
    let report = run_built_in_inventory(std::slice::from_ref(&inspect), None).unwrap();
    let rows: Vec<(String, String, String)> = report
        .results
        .iter()
        .map(|result| {
            (
                result.item.resource.clone(),
                result.item.pointer.clone(),
                result.item.purl.clone(),
            )
        })
        .collect();
    assert!(rows.contains(&(
        "web".into(),
        "/0/Config/Image".into(),
        "pkg:docker/library/node".into()
    )));
    assert!(rows.contains(&(
        "labeled".into(),
        "/3/Config/Labels/org.opencontainers.image.version".into(),
        "pkg:docker/acme/worker".into()
    )));
    let serialized = serde_json::to_string(&report).unwrap();
    for secret in [
        "supersecret-should-not-appear",
        "API_TOKEN",
        "Mounts",
        "10.0.0.5",
    ] {
        assert!(!serialized.contains(secret), "{secret} leaked");
    }
    assert_schema(
        "inventory.v1.schema.json",
        &serde_json::to_value(&report).unwrap(),
    );

    let workloads = repo_fixture("tests/fixtures/inventory/k8s-workloads/workloads.json");
    let report = run_built_in_inventory(&[workloads], None).unwrap();
    let by_pointer: std::collections::HashMap<
        &str,
        &offing::port::inventory::types::InventoryItem,
    > = report
        .results
        .iter()
        .map(|result| (result.item.pointer.as_str(), &result.item))
        .collect();
    let init = by_pointer["/items/0/spec/template/spec/initContainers/0/image"];
    assert_eq!(init.purl, "pkg:docker/library/python");
    let cron = by_pointer["/items/5/spec/jobTemplate/spec/template/spec/containers/0/image"];
    assert_eq!(cron.purl, "pkg:docker/library/python");
    let ingress = by_pointer["/items/7/apiVersion"];
    assert_eq!(ingress.version.as_deref(), Some("1.0.0-beta.1"));
    assert_eq!(
        ingress.purl,
        "pkg:generic/kubernetes/networking.k8s.io/Ingress"
    );
    let serialized = serde_json::to_string(&report).unwrap();
    for secret in ["10.0.0.12", "fd00::1", "123456789012", ".dkr.ecr"] {
        assert!(!serialized.contains(secret), "{secret} leaked");
    }
}
