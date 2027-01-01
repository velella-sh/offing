mod artifacts_common;

use artifacts_common::{TempDir, assert_schema, fixture_files, repo_fixture};
use offing::port::check_dependency::check_dependency;
use offing::port::sbom::input::{
    ScanInputOptions, scan_cyclone_dx, scan_cyclone_dx_file, scan_ebb_with, scan_sbom_input,
    scan_spdx, scan_spdx_file,
};
use offing::port::sbom_scan::scan_sbom_file;
use serde_json::{Value, json};

fn bom(components: Value) -> Value {
    json!({ "bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1, "components": components })
}

fn error_name<T: std::fmt::Debug>(
    result: Result<T, offing::port::offing_error::PortError>,
) -> (String, String) {
    let error = result.expect_err("expected an error");
    (error.name, error.message)
}

#[test]
fn cyclonedx_fixture_has_lifecycle_findings_in_pointer_order() {
    let path = repo_fixture("tests/fixtures/cyclonedx/input.json");
    let results = scan_cyclone_dx_file(&path).unwrap();
    let locations: Vec<&str> = results
        .iter()
        .map(|item| item["location"].as_str().unwrap())
        .collect();
    assert_eq!(
        locations,
        [
            "/components/0",
            "/components/1/components/0",
            "/components/1/components/1",
            "/components/2",
            "/components/3",
            "/metadata/component"
        ]
    );
    assert_eq!(results[0]["bomRef"], "request-2.88.2");
    assert_eq!(results[0]["version"], "2.88.2");
    assert_eq!(results[0]["status"], "affected");
    assert_eq!(
        results[0]["findings"][0]["ruleId"],
        "npm.package.request.deprecated"
    );
    assert!(
        !results[0]["findings"][0]["sources"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(results[0]["findings"][0]["replacement"].is_string());
    assert!(results[0]["severity"].is_string());
    assert_eq!(results[1]["purl"], "pkg:pypi/django-nose");
    assert_eq!(results[2]["status"], "not-affected");
    assert_eq!(results[3]["version"], "v5");
    assert_eq!(results[4]["status"], "version-dependent");
}

#[test]
fn real_dependency_checks_cover_every_status_and_match_the_schema() {
    let cases = [
        (
            json!({ "purl": "pkg:npm/request", "version": "2.88.2" }),
            "affected",
        ),
        (
            json!({ "purl": "pkg:npm/express", "version": "4.0.0" }),
            "not-affected",
        ),
        (
            json!({ "purl": "pkg:github/actions/checkout" }),
            "version-dependent",
        ),
        (
            json!({ "purl": "pkg:npm/offing-no-such-package", "version": "1.0.0" }),
            "no-data",
        ),
    ];
    for (input, expected) in cases {
        let result = check_dependency(&input).unwrap();
        assert_eq!(result["schemaVersion"], "offing.check.v1", "{input}");
        assert_eq!(result["status"], expected, "{input}");
        assert_schema("check.v1.schema.json", &result);
    }
}

#[test]
fn scan_sbom_result_matches_the_scan_schema() {
    let fixture = repo_fixture("tests/fixtures/cyclonedx/input.json");
    let input: Value = serde_json::from_str(&std::fs::read_to_string(&fixture).unwrap()).unwrap();
    let result = offing::port::sbom_scan::scan_sbom(&input, ".", "bom.json").unwrap();
    assert_schema(
        "scan.v1.schema.json",
        &serde_json::to_value(&result).unwrap(),
    );
}

#[test]
fn component_version_fills_a_versionless_purl_and_empty_boms_are_ignored() {
    let results = scan_cyclone_dx(&bom(
        json!([{ "purl": "pkg:github/actions/checkout", "version": "v4" }]),
    ))
    .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["version"], "v4");
    assert_eq!(results[0]["status"], "affected");

    for spec in ["1.3", "1.4", "1.5", "1.6"] {
        let input = json!({
            "bomFormat": "CycloneDX",
            "specVersion": spec,
            "version": 1,
            "components": [{ "name": "local", "components": [] }]
        });
        let before = input.clone();
        assert!(scan_cyclone_dx(&input).unwrap().is_empty());
        assert_eq!(input, before);
    }
    assert!(
        scan_cyclone_dx(&json!({ "bomFormat": "CycloneDX", "specVersion": "1.6", "metadata": {} }))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn malformed_cyclonedx_and_component_fields_are_rejected_with_context() {
    let invalid = [
        json!(null),
        json!([]),
        json!({}),
        json!({ "bomFormat": "SPDX", "specVersion": "1.6" }),
        json!({ "bomFormat": "CycloneDX", "specVersion": "2.0" }),
        json!({ "bomFormat": "CycloneDX", "specVersion": 1.6 }),
        bom(json!({})),
        bom(json!([null])),
        bom(json!([[]])),
        bom(json!([{ "components": {} }])),
        bom(json!([{ "purl": 1 }])),
        bom(json!([{ "purl": "pkg:npm/request", "version": 1 }])),
        bom(json!([{ "purl": "pkg:npm/request", "bom-ref": 1 }])),
        json!({ "bomFormat": "CycloneDX", "specVersion": "1.6", "metadata": null }),
        json!({ "bomFormat": "CycloneDX", "specVersion": "1.6", "metadata": [] }),
        json!({ "bomFormat": "CycloneDX", "specVersion": "1.6", "metadata": { "component": null } }),
    ];
    for input in invalid {
        let (name, _) = error_name(scan_cyclone_dx(&input));
        assert_eq!(name, "CycloneDxError", "{input}");
    }
    for purl in [
        "not-a-purl",
        "pkg:npm/%ZZ",
        "pkg:github/actions/checkout@latest",
    ] {
        let (name, message) = error_name(scan_cyclone_dx(&bom(json!([{ "purl": purl }]))));
        assert_eq!(name, "CycloneDxError");
        assert!(message.contains("/components/0"), "{message}");
    }
}

#[test]
fn cyclonedx_deep_nesting_and_file_errors() {
    let mut component = serde_json::Map::new();
    component.insert("purl".into(), Value::String("pkg:npm/request".into()));
    let mut value = Value::Object(component);
    for _ in 0..1000 {
        let mut wrapper = serde_json::Map::new();
        wrapper.insert("components".into(), Value::Array(vec![value]));
        value = Value::Object(wrapper);
    }
    let mut body = serde_json::Map::new();
    body.insert("bomFormat".into(), Value::String("CycloneDX".into()));
    body.insert("specVersion".into(), Value::String("1.6".into()));
    body.insert("version".into(), json!(1));
    body.insert("components".into(), Value::Array(vec![value]));
    let input = Value::Object(body);
    let results = scan_cyclone_dx(&input).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["status"], "affected");
    // serde_json drops nested values recursively; keep the deep fixture out of the test thread stack.
    std::mem::forget(input);

    let temp = TempDir::new("sbom-file");
    let missing = temp.path().join("bom.json");
    let (name, message) = error_name(scan_cyclone_dx_file(missing.to_str().unwrap()));
    assert_eq!(name, "CycloneDxError");
    assert!(message.starts_with("Cannot read CycloneDX BOM"));
    let path = temp.path().join("bom.json");
    std::fs::write(&path, "{").unwrap();
    assert!(
        error_name(scan_cyclone_dx_file(path.to_str().unwrap()))
            .1
            .starts_with("Cannot read CycloneDX BOM")
    );
    std::fs::write(&path, "{}").unwrap();
    assert!(
        error_name(scan_cyclone_dx_file(path.to_str().unwrap()))
            .1
            .starts_with("Expected a CycloneDX SBOM:")
    );
}

#[test]
fn file_scanners_decode_invalid_utf8_like_node_and_keep_bom_and_error_format() {
    let cyclonedx =
        repo_fixture("crates/offing/tests/fixtures/artifact-files/cyclonedx-invalid-utf8.json");
    let results = scan_cyclone_dx_file(&cyclonedx).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["purl"], "pkg:npm/request");
    assert_eq!(results[0]["version"], "2.88.2");
    assert_eq!(results[0]["status"], "affected");

    let spdx = repo_fixture("crates/offing/tests/fixtures/artifact-files/spdx-invalid-utf8.json");
    let results = scan_spdx_file(&spdx).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["purl"], "pkg:npm/request");
    assert_eq!(results[0]["version"], "2.88.2");
    assert_eq!(results[0]["status"], "affected");

    for (fixture, prefix) in [
        ("cyclonedx-bom.json", "Cannot read CycloneDX BOM"),
        ("cyclonedx-invalid-json.json", "Cannot read CycloneDX BOM"),
    ] {
        let path = repo_fixture(&format!(
            "crates/offing/tests/fixtures/artifact-files/{fixture}"
        ));
        let (name, message) = error_name(scan_cyclone_dx_file(&path));
        assert_eq!(name, "CycloneDxError");
        assert!(message.starts_with(prefix), "{message}");
    }
    for (fixture, prefix) in [
        ("spdx-bom.json", "Cannot read SPDX document"),
        ("spdx-invalid-json.json", "Cannot read SPDX document"),
    ] {
        let path = repo_fixture(&format!(
            "crates/offing/tests/fixtures/artifact-files/{fixture}"
        ));
        let (name, message) = error_name(scan_spdx_file(&path));
        assert_eq!(name, "SpdxError");
        assert!(message.starts_with(prefix), "{message}");
    }
}

#[test]
fn spdx_fixture_reports_reference_locations_and_errors() {
    let path = repo_fixture("tests/fixtures/spdx/input.json");
    let results = scan_spdx_file(&path).unwrap();
    let locations: Vec<&str> = results
        .iter()
        .map(|item| item["location"].as_str().unwrap())
        .collect();
    assert_eq!(
        locations,
        [
            "/packages/0/externalRefs/0",
            "/packages/1/externalRefs/0",
            "/packages/2/externalRefs/0",
            "/packages/3/externalRefs/0",
            "/packages/4/externalRefs/0",
            "/packages/5/externalRefs/1"
        ]
    );
    assert_eq!(results[0]["spdxId"], "SPDXRef-request");
    assert_eq!(results[0]["version"], "2.88.2");
    assert_eq!(results[0]["status"], "affected");
    assert_eq!(results[1]["purl"], "pkg:pypi/django-nose");
    assert_eq!(results[2]["status"], "not-affected");
    assert_eq!(results[3]["version"], "v5");
    assert_eq!(results[4]["status"], "version-dependent");

    let all = fixture_files("tests/fixtures/spdx");
    assert!(all.iter().any(|file| file.ends_with("input.json")));

    let document = |packages: Value| {
        json!({
            "spdxVersion": "SPDX-2.3",
            "dataLicense": "CC0-1.0",
            "SPDXID": "SPDXRef-DOCUMENT",
            "packages": packages
        })
    };
    let pkg = |id: &str, version: Option<&str>| {
        let mut value = json!({
            "name": id,
            "SPDXID": id,
            "externalRefs": [{
                "referenceCategory": "PACKAGE-MANAGER",
                "referenceType": "purl",
                "referenceLocator": "pkg:github/actions/checkout"
            }]
        });
        if let Some(version) = version {
            value["versionInfo"] = json!(version);
        }
        value
    };
    let result = scan_spdx(&document(json!([pkg("SPDXRef-checkout", Some("v4"))]))).unwrap();
    assert_eq!(result[0]["version"], "v4");
    assert_eq!(result[0]["status"], "affected");
    assert!(scan_spdx(&document(json!([]))).unwrap().is_empty());
    assert!(
        scan_spdx(&document(
            json!([{ "name": "local", "SPDXID": "SPDXRef-local" }])
        ))
        .unwrap()
        .is_empty()
    );

    let bad = [
        json!(null),
        json!([]),
        json!({}),
        json!({ "spdxVersion": "SPDX-2.2" }),
        json!({ "spdxVersion": 2.3 }),
        json!({ "spdxVersion": "SPDX-2.3", "packages": {} }),
        document(json!([null])),
        document(json!([[]])),
        document(json!([{ "SPDXID": "SPDXRef-example", "externalRefs": {} }])),
        document(json!([{ "SPDXID": "SPDXRef-example", "externalRefs": [null] }])),
        document(json!([{ "SPDXID": "SPDXRef-example", "externalRefs": [{}] }])),
        document(json!([{ "SPDXID": 1, "externalRefs": [{
            "referenceType": "purl", "referenceLocator": "pkg:npm/request"
        }] }])),
    ];
    for input in bad {
        let (name, message) = error_name(scan_spdx(&input));
        assert_eq!(name, "SpdxError", "{input}");
        assert!(message.starts_with("Expected an SPDX SBOM:"), "{message}");
    }
}

#[test]
fn missing_purl_names_keep_padding_and_fall_back_for_blank_names() {
    let mut names: Vec<(String, String)> = Vec::new();
    let mut options = ScanInputOptions {
        check: None,
        on_missing_purl: Some(&mut |name, pointer| {
            names.push((name.to_owned(), pointer.to_owned()));
        }),
        on_component: None,
    };
    let document = bom(json!([
        { "name": "  orders  " },
        { "name": "   " },
        { "name": "" },
        {}
    ]));
    assert!(
        scan_ebb_with(&document, &mut options, "cyclonedx")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        names,
        [
            ("  orders  ".into(), "/components/0".into()),
            ("/components/1".into(), "/components/1".into()),
            ("/components/2".into(), "/components/2".into()),
            ("/components/3".into(), "/components/3".into()),
        ]
    );

    names.clear();
    let mut options = ScanInputOptions {
        check: None,
        on_missing_purl: Some(&mut |name, pointer| {
            names.push((name.to_owned(), pointer.to_owned()));
        }),
        on_component: None,
    };
    let syft = json!({
        "descriptor": { "name": "syft" },
        "artifacts": [
            { "name": "  padded  " },
            { "name": "   " },
            {}
        ]
    });
    assert!(scan_sbom_input(&syft, &mut options).unwrap().is_empty());
    assert_eq!(
        names,
        [
            ("  padded  ".into(), "/artifacts/0".into()),
            ("/artifacts/1".into(), "/artifacts/1".into()),
            ("/artifacts/2".into(), "/artifacts/2".into()),
        ]
    );
}

#[test]
fn spdx_multiple_references_are_checked_once_each() {
    let document = json!({
        "spdxVersion": "SPDX-2.3",
        "dataLicense": "CC0-1.0",
        "SPDXID": "SPDXRef-DOCUMENT",
        "packages": [{
            "name": "multi",
            "SPDXID": "SPDXRef-multi",
            "versionInfo": "2.88.2",
            "externalRefs": [
                { "referenceCategory": "SECURITY", "referenceType": "cpe23Type", "referenceLocator": "cpe:2.3:a:example:example:1:*" },
                { "referenceCategory": "PACKAGE-MANAGER", "referenceType": "purl", "referenceLocator": "pkg:npm/request" },
                { "referenceCategory": "PACKAGE-MANAGER", "referenceType": "PURL", "referenceLocator": "pkg:npm/request" }
            ]
        }]
    });
    let results = scan_spdx(&document).unwrap();
    let locations: Vec<&str> = results
        .iter()
        .map(|item| item["location"].as_str().unwrap())
        .collect();
    assert_eq!(
        locations,
        ["/packages/0/externalRefs/1", "/packages/0/externalRefs/2"]
    );
    assert!(results.iter().all(|item| item["status"] == "affected"));
}

#[test]
fn sbom_scan_reports_spdx3_syft_and_unclassified_components() {
    let root = TempDir::new("sbom-scan");
    root.write(
        "spdx3.json",
        &serde_json::to_string(&json!({
            "@context": "https://spdx.org/rdf/3.0.1/spdx-context.jsonld",
            "@graph": [
                { "type": "SpdxDocument", "name": "fixture" },
                { "type": "software_Package", "name": "request", "software_packageVersion": "2.88.2",
                  "externalIdentifier": { "externalIdentifierType": "packageUrl", "identifier": "pkg:npm/request" } },
                { "type": "software_Package", "name": "no identity" }
            ]
        }))
        .unwrap(),
    );
    let result = scan_sbom_file("spdx3.json", Some(&root.text()), false).unwrap();
    assert_eq!(result.findings[0].rule_id, "npm.package.request.deprecated");
    assert_eq!(
        result.findings[0].location.json_pointer.as_deref(),
        Some("/@graph/1")
    );
    assert_eq!(
        result.unclassified.as_ref().unwrap().references[0]
            .location
            .json_pointer
            .as_deref(),
        Some("/@graph/2")
    );

    root.write(
        "syft.json",
        &serde_json::to_string(&json!({
            "descriptor": { "name": "syft" },
            "artifacts": [
                { "name": "request", "purl": "pkg:npm/request@2.88.2", "version": "2.88.1" },
                { "name": "checkout", "purl": "pkg:github/actions/checkout", "version": "v4" },
                { "name": "unknown local component", "purl": "" },
                { "name": "another component" }
            ]
        }))
        .unwrap(),
    );
    let result = scan_sbom_file("syft.json", Some(&root.text()), false).unwrap();
    let pointers: Vec<&str> = result
        .findings
        .iter()
        .filter_map(|finding| finding.location.json_pointer.as_deref())
        .collect();
    assert_eq!(pointers, ["/artifacts/1", "/artifacts/0"]);
    assert_eq!(
        result
            .unclassified
            .as_ref()
            .unwrap()
            .references
            .iter()
            .map(|item| item.location.json_pointer.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["/artifacts/2", "/artifacts/3"]
    );
    assert!(
        result
            .data
            .as_ref()
            .is_some_and(|data| !data.version.is_empty())
    );
    assert_eq!(result.coverage.as_ref().unwrap().files_read, ["syft.json"]);
}

#[test]
fn sbom_scan_rejects_malformed_syft_and_guards_action_roots() {
    let root = TempDir::new("sbom-syft-errors");
    let cases = [
        (json!(null), "artifacts must be an array"),
        (json!([null]), "Syft /artifacts/0 must be an object"),
        (
            json!([{ "purl": 42 }]),
            "Syft /artifacts/0 purl and version must be strings",
        ),
        (
            json!([{ "purl": "pkg:npm/request", "version": 42 }]),
            "Syft /artifacts/0 purl and version must be strings",
        ),
        (
            json!([{ "purl": "not-a-purl" }]),
            "Cannot check Syft /artifacts/0",
        ),
    ];
    for (artifacts, message) in cases {
        root.write(
            "bad.json",
            &serde_json::to_string(
                &json!({ "descriptor": { "name": "syft" }, "artifacts": artifacts }),
            )
            .unwrap(),
        );
        let error = scan_sbom_file("bad.json", Some(&root.text()), false).unwrap_err();
        assert_eq!(error.code.as_deref(), Some("invalid-sbom"));
        assert!(error.message.contains(message), "{}", error.message);
    }
    root.write("empty.json", "{}");
    let error = scan_sbom_file("empty.json", Some(&root.text()), false).unwrap_err();
    assert_eq!(error.code.as_deref(), Some("invalid-sbom"));
    root.write("other.json", "{}");
    let error = scan_sbom_file("other.json", Some(&root.text()), false).unwrap_err();
    assert!(
        error
            .message
            .contains("Expected a CycloneDX, SPDX 2.3/3.0 or Syft JSON SBOM")
    );
    let error = scan_sbom_file(&root.text(), Some(&root.text()), false).unwrap_err();
    assert!(error.message.contains("Expected a regular SBOM file"));
    let error = scan_sbom_file("-", Some(&root.text()), true).unwrap_err();
    assert!(error.message.contains("requires a workspace file"));
    let outside = TempDir::new("sbom-outside");
    let absolute = outside.path().join("bom.json");
    std::fs::write(&absolute, "{}").unwrap();
    let error = scan_sbom_file(absolute.to_str().unwrap(), Some(&root.text()), true).unwrap_err();
    assert!(error.message.contains("inside the scan root"));
}

#[test]
fn scan_input_options_can_inject_checks_and_callbacks() {
    let checked = std::cell::RefCell::new(Vec::new());
    let mut missing = Vec::new();
    let check = |input: &Value| {
        checked.borrow_mut().push(input.clone());
        Ok(json!({
            "schemaVersion": "offing.check.v1",
            "purl": input["purl"],
            "status": "no-data",
            "findings": [],
            "message": "none"
        }))
    };
    let mut options = ScanInputOptions {
        check: Some(&check),
        on_missing_purl: Some(&mut |component, pointer| {
            missing.push((component.to_owned(), pointer.to_owned()));
        }),
        on_component: None,
    };
    let input = bom(json!([
        { "name": "no purl" },
        { "purl": "pkg:npm/request", "version": "2.88.2" }
    ]));
    let results =
        offing::port::sbom::input::scan_ebb_with(&input, &mut options, "cyclonedx").unwrap();
    assert_eq!(results.len(), 1);
    let checked = checked.borrow();
    assert_eq!(checked[0]["purl"], "pkg:npm/request");
    assert_eq!(checked[0]["version"], "2.88.2");
    assert_eq!(
        missing,
        [("no purl".to_owned(), "/components/0".to_owned())]
    );
}
