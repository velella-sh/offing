mod artifacts_common;

use std::cell::RefCell;

use artifacts_common::{TempDir, assert_schema, repo_fixture};
use indexmap::IndexMap;
use offing::differential::{Outcome, replay};
use offing::port::check_dependency::check_dependency;
use offing::port::check_snippet::{
    SnippetInput, SnippetScanMode, check_snippet, snippet_input_problem,
};
use offing::port::cli_artifact_scan::{artifact_flag, artifact_scan_problem};
use offing::port::compat_check::evaluate::evaluate_facts;
use offing::port::compat_check::support::{VersionFact, nearest, open_repository, versions_of};
use offing::port::drift::command::{
    AlignCollector, DriftCommandSeams, collect_alignments, drift_command_with,
};
use offing::port::drift::production_claims::{image_tag, repository_claims, value_at};
use offing::port::image_scan::index::scan_image;
use offing::port::image_scan::input::{ImageInput, read_image};
use offing::port::image_scan::inventory::{evidence_file, inventory};
use offing::port::infra_compat::gpu::evaluate_gpu;
use offing::port::infra_compat::kubernetes::evaluate_kubernetes;
use offing::port::inventory::command::{redact_resource, render_inventory_text};
use offing::port::inventory::index::{inventory_importers, parse_export, run_built_in_inventory};
use offing::port::inventory::types::{InventoryImporter, InventoryReport};
use offing::port::offing_error::{PortError, PortResult};
use offing::port::sbom::input::{
    ScanInputOptions, scan_cyclone_dx_file, scan_ebb_with, scan_sbom_input, scan_spdx_file,
};
use offing::port::sbom_scan::scan_sbom_file;
use offing::port::snippet_runtime::{
    SnippetProjectFile, snippet_runtime_summary, snippet_target_declarations,
};
use offing::port::snippet_symbols::snippet_symbol_findings;
use offing::port::upgrade::direct::{
    FileChange, RegularFile, UpgradeDriftCollector, UpgradeSeams, plan_upgrade_with,
};
use offing::types::{ScanResult, SourceLanguage};
use serde::Serialize;
use serde_json::{Map, Value, json};

const RECORDING: &str = include_str!("../../../rust/module-cases/artifacts.json");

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

fn value_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn port_error_outcome(error: PortError) -> Outcome {
    Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn result_outcome<T: Serialize>(result: PortResult<T>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => Ok(port_error_outcome(error)),
    }
}

fn option_outcome<T: Serialize>(value: Option<T>) -> Result<Outcome, String> {
    match value {
        Some(value) => value_outcome(value),
        None => Ok(Outcome::Undefined),
    }
}

fn string<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn strings(input: &Value, key: &str) -> Vec<String> {
    input
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn file_contents(contents: &Value) -> Result<Vec<u8>, String> {
    if let Some(text) = contents.as_str() {
        return Ok(text.as_bytes().to_vec());
    }
    if let Some(fixture) = contents.get("fixturePath").and_then(Value::as_str) {
        return std::fs::read(repo_fixture(fixture))
            .map_err(|error| format!("fixture {fixture}: {error}"));
    }
    if let Some(bytes) = contents.get("bytes").and_then(Value::as_array) {
        return bytes
            .iter()
            .map(|value| {
                value
                    .as_u64()
                    .filter(|byte| *byte <= 255)
                    .map(|byte| byte as u8)
                    .ok_or_else(|| format!("invalid byte {value}"))
            })
            .collect();
    }
    Err(format!("unsupported file contents {contents}"))
}

fn write_files(temp: &TempDir, input: &Value) -> Result<(), String> {
    if let Some(files) = input.get("files").and_then(Value::as_object) {
        for (path, contents) in files {
            temp.write_bytes(path, &file_contents(contents)?);
        }
    }
    Ok(())
}

fn normalize_root_strings(value: &mut Value, root: &str) {
    match value {
        Value::String(text) => {
            if text.contains(root) {
                *text = text.replace(root, "<root>");
            }
        }
        Value::Array(items) => {
            for item in items {
                normalize_root_strings(item, root);
            }
        }
        Value::Object(map) => {
            for item in map.values_mut() {
                normalize_root_strings(item, root);
            }
        }
        _ => {}
    }
}

fn normalize_scan_result(value: &mut Value, root: &str) {
    normalize_root_strings(value, root);
    let Some(object) = value.as_object_mut() else {
        return;
    };
    if object.contains_key("scannedAt") {
        object.insert("scannedAt".into(), json!("2026-01-01T00:00:00.000Z"));
    }
    let Some(data) = object.get_mut("data").and_then(Value::as_object_mut) else {
        return;
    };
    if data.contains_key("version") {
        data.insert("version".into(), json!("<data-version>"));
    }
    if data.contains_key("ageDays") {
        data.insert("ageDays".into(), json!(0));
    }
    if data.contains_key("stale") {
        data.insert("stale".into(), json!(false));
    }
}

fn check_for(spec: &Map<String, Value>, request: &Value) -> PortResult<Value> {
    let purl = request
        .get("purl")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let version = request.get("version").and_then(Value::as_str);
    let versioned = match version {
        Some(version) => format!("{purl}@{version}"),
        None => purl.clone(),
    };
    let entry = spec.get(&versioned).or_else(|| spec.get(&purl));
    match entry {
        None => {
            let mut value = Map::new();
            value.insert("schemaVersion".into(), json!("offing.check.v1"));
            value.insert("purl".into(), Value::String(purl));
            if let Some(version) = version {
                value.insert("version".into(), Value::String(version.to_owned()));
            }
            value.insert("status".into(), json!("no-data"));
            value.insert("findings".into(), json!([]));
            value.insert(
                "message".into(),
                json!(format!("No lifecycle rule matches {versioned}.")),
            );
            Ok(Value::Object(value))
        }
        Some(entry) => {
            if let Some(error) = entry.get("error") {
                let message = error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let name = error
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("CheckDependencyError");
                let code = error
                    .get("code")
                    .and_then(Value::as_str)
                    .unwrap_or("invalid-purl");
                Err(PortError::named(name, code, message))
            } else {
                Ok(entry.clone())
            }
        }
    }
}

fn sbom_scan(input: &Value) -> Result<Outcome, String> {
    let document = input.get("document").cloned().unwrap_or(Value::Null);
    let api = input.get("api").and_then(Value::as_str).unwrap_or("auto");
    let spec = input.get("check").and_then(Value::as_object);
    let missing: RefCell<Vec<Value>> = RefCell::new(Vec::new());
    let results = {
        let mut missing_callback = |name: &str, pointer: &str| {
            missing
                .borrow_mut()
                .push(json!({ "name": name, "pointer": pointer }));
        };
        let check_callback = |request: &Value| -> PortResult<Value> {
            match spec {
                Some(spec) => check_for(spec, request),
                None => Ok(Value::Null),
            }
        };
        let mut options = ScanInputOptions {
            check: None,
            on_missing_purl: Some(&mut missing_callback),
            on_component: None,
        };
        if spec.is_some() {
            options.check = Some(&check_callback);
        }
        match api {
            "cyclonedx" => scan_ebb_with(&document, &mut options, "cyclonedx"),
            "spdx" => scan_ebb_with(&document, &mut options, "spdx"),
            _ => scan_sbom_input(&document, &mut options),
        }
    };
    let missing = missing.into_inner();
    match results {
        Ok(results) => {
            let results: Vec<Value> = results
                .into_iter()
                .map(|mut result| {
                    if let Some(object) = result.as_object_mut() {
                        object.remove("data");
                    }
                    result
                })
                .collect();
            value_outcome(json!({ "results": results, "missing": missing }))
        }
        Err(error) => Ok(port_error_outcome(error)),
    }
}

fn image_root(input: &Value) -> Result<(TempDir, String), String> {
    let archive = repo_fixture(string(input, "archivePath")?);
    let bytes = std::fs::read(&archive).map_err(|error| error.to_string())?;
    let temp = TempDir::new("differential-image");
    temp.write_bytes("fixture.tar.gz", &bytes);
    let root = temp.text();
    Ok((temp, root))
}

fn inventory_importer_value(input: &Value) -> Result<Outcome, String> {
    let id = string(input, "importer")?;
    let file = string(input, "file")?;
    let document = input.get("document").cloned().unwrap_or(Value::Null);
    let importers = inventory_importers();
    let importer = importers
        .iter()
        .find(|candidate| candidate.id == id)
        .ok_or_else(|| format!("unknown importer {id}"))?;
    let detected = importer.detect(&document, file);
    let items = if detected {
        importer.items(&document, file)
    } else {
        Vec::new()
    };
    value_outcome(json!({
        "id": importer.id,
        "registries": importer.registries,
        "detected": detected,
        "items": items,
    }))
}

fn inventory_run_value(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("differential-inventory");
    write_files(&temp, input)?;
    let files = input
        .get("files")
        .and_then(Value::as_object)
        .map(|map| {
            map.keys()
                .map(|name| temp.path().join(name).to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let only = input.get("only").and_then(Value::as_str);
    let report = match run_built_in_inventory(&files, only) {
        Ok(report) => report,
        Err(error) => return Ok(port_error_outcome(error)),
    };
    let base = |path: &str| path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned();
    let results: Vec<Value> = report
        .results
        .iter()
        .map(|result| {
            let mut item = result.item.clone();
            item.file = base(&item.file);
            json!({ "item": item, "check": result.check })
        })
        .collect();
    let unrecognized: Vec<String> = report.unrecognized.iter().map(|path| base(path)).collect();
    value_outcome(json!({
        "schemaVersion": report.schema_version,
        "results": results,
        "unrecognized": unrecognized,
    }))
}

fn repository_value(input: &Value, kind: &str) -> Result<Outcome, String> {
    let temp = TempDir::new(&format!("differential-{kind}"));
    write_files(&temp, input)?;
    let root = temp.text();
    let _ = kind;
    value_outcome(repository_claims(&root))
}

fn compat_repository_value(input: &Value, kind: &str) -> Result<Outcome, String> {
    let temp = TempDir::new(&format!("differential-{kind}"));
    write_files(&temp, input)?;
    let root = temp.text();
    let repository = match open_repository(&root, None) {
        Ok(repository) => repository,
        Err(error) => return Ok(port_error_outcome(error)),
    };
    match kind {
        "gpu" => {
            let facts: Vec<VersionFact> =
                serde_json::from_value(input.get("facts").cloned().unwrap_or_else(|| json!([])))
                    .map_err(|error| error.to_string())?;
            result_outcome(evaluate_gpu(&repository, &facts))
        }
        _ => result_outcome(evaluate_kubernetes(&repository)),
    }
}

fn drift_command_value(input: &Value) -> Result<Outcome, String> {
    let args = strings(input, "args");
    let analyze = |_: &str, _: Option<&str>| -> PortResult<Value> {
        Err(PortError::plain("adapter: analyze seam"))
    };
    let production = |_: &str, _: &[String]| -> PortResult<Value> {
        Err(PortError::plain("adapter: production seam"))
    };
    let render = |_: &Value| String::new();
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let seams = DriftCommandSeams {
        collectors: Vec::new(),
        analyze: &analyze,
        production_drift: &production,
        render_production_drift: &render,
        stdout: &mut stdout,
        stderr: &mut stderr,
    };
    let code = match drift_command_with(&args, seams) {
        Ok(code) => code,
        Err(error) => return Ok(port_error_outcome(error)),
    };
    let stdout = String::from_utf8_lossy(&stdout).into_owned();
    let stderr = String::from_utf8_lossy(&stderr).into_owned();
    value_outcome(json!({ "code": code, "stdout": stdout, "stderr": stderr }))
}

fn language_from(value: &str) -> Result<SourceLanguage, String> {
    Ok(match value {
        "go" => SourceLanguage::Go,
        "java" => SourceLanguage::Java,
        "csharp" => SourceLanguage::Csharp,
        "python" => SourceLanguage::Python,
        "javascript" => SourceLanguage::Javascript,
        "typescript" => SourceLanguage::Typescript,
        other => return Err(format!("unknown language {other}")),
    })
}

fn js_error_outcome(error: offing::port::required::JsError) -> Outcome {
    Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn upgrade_validation_value(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("differential-upgrade");
    write_files(&temp, input)?;
    let name = string(input, "name")?;
    let version = string(input, "version")?;
    let seams = UpgradeSeams::minimal();
    match plan_upgrade_with(&temp.text(), name, version, "2026-01-01", &seams) {
        Ok(plan) => value_outcome(plan),
        Err(error) => Ok(port_error_outcome(error)),
    }
}

fn sbom_file_value(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("differential-sbom-file");
    write_files(&temp, input)?;
    let root = temp.text();
    let file = string(input, "file")?;
    match scan_sbom_file(file, Some(&root), false) {
        Ok(result) => {
            let mut value = serde_json::to_value(&result).map_err(|error| error.to_string())?;
            normalize_scan_result(&mut value, &root);
            value_outcome(value)
        }
        Err(mut error) => {
            error.message = error.message.replace(&root, "<root>");
            Ok(port_error_outcome(error))
        }
    }
}

fn sbom_scan_file_value(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("differential-sbom-scan-file");
    write_files(&temp, input)?;
    let root = temp.text();
    let path = temp
        .path()
        .join(string(input, "file")?)
        .to_string_lossy()
        .into_owned();
    let result = match string(input, "format")? {
        "cyclonedx" => scan_cyclone_dx_file(&path),
        "spdx" => scan_spdx_file(&path),
        other => return Err(format!("unknown SBOM format {other}")),
    };
    match result {
        Ok(mut results) => {
            for result in &mut results {
                if let Some(object) = result.as_object_mut() {
                    object.remove("data");
                }
            }
            let mut value = Value::Array(results);
            normalize_root_strings(&mut value, &root);
            value_outcome(value)
        }
        Err(mut error) => {
            error.message = error.message.replace(&root, "<root>");
            Ok(port_error_outcome(error))
        }
    }
}

fn snippet_check_value(input: &Value) -> Result<Outcome, String> {
    let path = string(input, "path")?;
    let content = string(input, "content")?;
    let project = match input.get("project") {
        Some(value) if !value.is_null() => Some(
            serde_json::from_value::<SnippetProjectFile>(value.clone())
                .map_err(|error| format!("invalid project: {error}"))?,
        ),
        _ => None,
    };
    let recorded: ScanResult = serde_json::from_value(
        input
            .get("scan")
            .cloned()
            .ok_or_else(|| "snippet.check needs recorded scan".to_owned())?,
    )
    .map_err(|error| format!("invalid recorded scan: {error}"))?;
    let scan = |_: &str| Ok(recorded.clone());
    let snippet = SnippetInput {
        path: path.to_owned(),
        content: content.to_owned(),
        project,
    };
    let mode = match string(input, "mode")? {
        "normal" => SnippetScanMode::Normal(&scan),
        "override" => SnippetScanMode::Override(&scan),
        other => return Err(format!("unknown snippet.check mode {other}")),
    };
    match check_snippet(&snippet, Some(mode)) {
        Ok(value) => value_outcome(value),
        Err(error) => Ok(port_error_outcome(error)),
    }
}

fn align_key(pin: &Value) -> String {
    format!(
        "{}|{}|{}|{}",
        pin.get("path").and_then(Value::as_str).unwrap_or_default(),
        pin.get("line")
            .and_then(Value::as_f64)
            .map(|line| line as i64)
            .unwrap_or(0),
        pin.get("source")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        pin.get("raw").and_then(Value::as_str).unwrap_or_default()
    )
}

fn align_collector(runtime: &str, alignments: &Value) -> AlignCollector {
    let alignments = alignments.clone();
    AlignCollector {
        runtime: runtime.to_owned(),
        align: Some(Box::new(move |pin, _line, _release| {
            alignments
                .get(align_key(pin))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })),
    }
}

fn drift_align_value(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("differential-drift-align");
    write_files(&temp, input)?;
    let root = temp.text();
    let runtime = string(input, "runtime")?;
    let release = string(input, "release")?;
    let report = input.get("report").cloned().unwrap_or(Value::Null);
    let alignments = input
        .get("alignments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let analyze = |_: &str, _: Option<&str>| -> PortResult<Value> { Ok(report.clone()) };
    let production = |_: &str, _: &[String]| -> PortResult<Value> {
        Err(PortError::plain("adapter: production seam"))
    };
    let render = |_: &Value| String::new();
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let args = vec![
        root.clone(),
        "--runtime".into(),
        runtime.to_owned(),
        "--align".into(),
        release.to_owned(),
    ];
    let seams = DriftCommandSeams {
        collectors: vec![align_collector(runtime, &alignments)],
        analyze: &analyze,
        production_drift: &production,
        render_production_drift: &render,
        stdout: &mut stdout,
        stderr: &mut stderr,
    };
    let code = match drift_command_with(&args, seams) {
        Ok(code) => code,
        Err(error) => return Ok(port_error_outcome(error)),
    };
    let (files, _) = match collect_alignments(
        &root,
        &report,
        release,
        &[align_collector(runtime, &alignments)],
    ) {
        Ok(value) => value,
        Err(error) => return Ok(port_error_outcome(error)),
    };
    let proposed: Map<String, Value> = files
        .into_iter()
        .map(|(path, file)| (path, Value::String(file.lines.join("\n"))))
        .collect();
    value_outcome(json!({
        "code": code,
        "stdout": String::from_utf8_lossy(&stdout),
        "stderr": String::from_utf8_lossy(&stderr),
        "files": proposed,
    }))
}

fn with_seams_encoder(input: &Value) -> Result<UpgradeSeams, String> {
    let seams_value = input.get("seams").cloned().unwrap_or_else(|| json!({}));
    let mut drift = Vec::new();
    for entry in seams_value
        .get("drift")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let runtime = entry
            .get("runtime")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let pins = entry
            .get("pins")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let alignments = entry.get("alignments").cloned();
        let align = alignments.map(|alignments| {
            Box::new(move |pin: &Value, _line: &str, _release: &str| {
                alignments
                    .get(align_key(pin))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            }) as offing::port::upgrade::direct::AlignFn
        });
        drift.push(UpgradeDriftCollector {
            runtime,
            collect: Box::new(move |_| Ok(pins.clone())),
            align,
        });
    }
    let runtime_map = seams_value
        .get("isUpgradeRuntime")
        .cloned()
        .unwrap_or(Value::Null);
    let is_upgrade_runtime = Box::new(move |runtime: &str| {
        runtime_map
            .get(runtime)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    });
    let move_value = seams_value
        .get("moveRuntimePins")
        .cloned()
        .unwrap_or(Value::Null);
    let changes: Vec<FileChange> = serde_json::from_value(
        move_value
            .get("changes")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )
    .map_err(|error| format!("invalid moveRuntimePins changes: {error}"))?;
    let refusals: Vec<(Value, String)> = move_value
        .get("refusals")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    Some((
                        item.get("pin")?.clone(),
                        item.get("reason")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let move_runtime_pins = Box::new(
        move |_: &str, _: &[Value], _: &str, refuse: &mut dyn FnMut(&Value, &str)| {
            for (pin, reason) in &refusals {
                refuse(pin, reason);
            }
            Ok(changes.clone())
        },
    );
    let analyze_report = seams_value
        .get("analyzeDrift")
        .cloned()
        .unwrap_or(Value::Null);
    let analyze_drift = Box::new(move |_: &str, _: &str| {
        if analyze_report.is_null() {
            Err(PortError::plain(
                "deferred: src/drift/index.ts analyzeDrift is not wired yet",
            ))
        } else {
            Ok(analyze_report.clone())
        }
    });
    let regular_map = seams_value
        .get("regularFile")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let regular_file = Box::new(move |_: &str, name: &str| match regular_map.get(name) {
        Some(entry) if entry.get("text").and_then(Value::as_str).is_some() => {
            RegularFile::Text(entry["text"].as_str().unwrap_or_default().to_owned())
        }
        Some(entry) if entry.get("reason").and_then(Value::as_str).is_some() => {
            RegularFile::Reason(entry["reason"].as_str().unwrap_or_default().to_owned())
        }
        _ => RegularFile::Reason(format!("{name} is missing or a symlink.")),
    });
    let mut overrides: Vec<(Vec<String>, String, String, String)> = Vec::new();
    for entry in seams_value
        .get("withOverride")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let section = entry
            .get("section")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let version = entry
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let result = entry
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        overrides.push((section, name, version, result));
    }
    let with_override = Box::new(
        move |manifest: &str, section: &[&str], name: &str, version: &str| {
            overrides
                .iter()
                .find(|(entry_section, entry_name, entry_version, _)| {
                    entry_name == name
                        && entry_version == version
                        && entry_section.len() == section.len()
                        && entry_section
                            .iter()
                            .zip(section)
                            .all(|(left, right)| left == right)
                })
                .map(|(_, _, _, result)| result.clone())
                .unwrap_or_else(|| manifest.to_owned())
        },
    );
    let lock_name = seams_value
        .get("lockfileName")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let lockfile_name = Box::new(move |_: &str| lock_name.clone());
    let run = Box::new(|_: &str, _: &[String], _: &str| {
        Err("deferred: src/fix/transitive.ts runPackageManager is not wired yet".into())
    });
    let published = Box::new(|_: &str, _: &str| false);
    let keep_variant = Box::new(|_: &str, _: &str, _: &str| {
        Err(PortError::plain(
            "deferred: src/fix/dockerfile.ts keepVariant is not wired yet",
        ))
    });
    Ok(UpgradeSeams {
        drift,
        is_upgrade_runtime,
        move_runtime_pins,
        analyze_drift,
        regular_file,
        with_override,
        lockfile_name,
        run,
        published,
        keep_variant,
        check_dependency: Box::new(check_dependency),
    })
}

fn upgrade_plan_value(input: &Value) -> Result<Outcome, String> {
    let temp = TempDir::new("differential-upgrade-plan");
    write_files(&temp, input)?;
    let root = temp.text();
    if input.get("git").and_then(Value::as_bool) == Some(true) {
        let _ = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status();
        let _ = std::process::Command::new("git")
            .args(["add", "-A"])
            .current_dir(&root)
            .status();
    }
    let name = string(input, "name")?;
    let version = string(input, "version")?;
    let seams = with_seams_encoder(input)?;
    match plan_upgrade_with(&root, name, version, "2026-01-01", &seams) {
        Ok(plan) => value_outcome(plan),
        Err(error) => Ok(port_error_outcome(error)),
    }
}

fn artifacts_adapter(input: &Value) -> Result<Outcome, String> {
    let op = string(input, "op")?;
    match op {
        "sbom.scan" => sbom_scan(input),
        "sbom.file" => sbom_file_value(input),
        "sbom.scanFile" => sbom_scan_file_value(input),
        "image.read" => {
            let (_temp, root) = image_root(input)?;
            let image = read_image(
                &ImageInput {
                    target: "fixture.tar.gz".into(),
                    pull: false,
                },
                &root,
                false,
            );
            match image {
                Ok(contents) => value_outcome(json!({
                    "config": contents.config,
                    "files": contents.files,
                })),
                Err(error) => Ok(port_error_outcome(error)),
            }
        }
        "image.scan" => {
            let (_temp, root) = image_root(input)?;
            match scan_image(
                &ImageInput {
                    target: "fixture.tar.gz".into(),
                    pull: false,
                },
                Some(&root),
                false,
            ) {
                Ok(result) => {
                    let value = serde_json::to_value(&result).map_err(|error| error.to_string())?;
                    value_outcome(json!({
                        "schemaVersion": value["schemaVersion"].clone(),
                        "image": value.get("image").cloned().unwrap_or(Value::Null),
                        "findings": value["findings"].clone(),
                        "diagnostics": value["diagnostics"].clone(),
                        "coverage": value.get("coverage").cloned().unwrap_or(Value::Null),
                    }))
                }
                Err(error) => Ok(port_error_outcome(error)),
            }
        }
        "image.inventory" => {
            let config = input.get("config").cloned().unwrap_or(Value::Null);
            let mut files = IndexMap::new();
            if let Some(map) = input.get("files").and_then(Value::as_object) {
                for (path, contents) in map {
                    files.insert(
                        path.clone(),
                        contents.as_str().unwrap_or_default().to_owned(),
                    );
                }
            }
            result_outcome(inventory(&config, &files))
        }
        "image.evidenceFile" => value_outcome(
            strings(input, "paths")
                .iter()
                .map(|path| evidence_file(path))
                .collect::<Vec<_>>(),
        ),
        "inventory.parseExport" => value_outcome(parse_export(string(input, "text")?)),
        "inventory.importer" => inventory_importer_value(input),
        "inventory.run" => inventory_run_value(input),
        "inventory.redact" => value_outcome(redact_resource(string(input, "resource")?)),
        "inventory.renderText" => {
            let report: InventoryReport =
                serde_json::from_value(input.get("report").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid inventory report: {error}"))?;
            let color = input.get("color").and_then(Value::as_bool);
            value_outcome(render_inventory_text(&report, color))
        }
        "compat.evaluateFacts" => {
            let facts: Vec<VersionFact> =
                serde_json::from_value(input.get("facts").cloned().unwrap_or_else(|| json!([])))
                    .map_err(|error| format!("invalid facts: {error}"))?;
            result_outcome(evaluate_facts(&facts))
        }
        "compat.versionsOf" => {
            let fact: VersionFact =
                serde_json::from_value(input.get("fact").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid fact: {error}"))?;
            value_outcome(versions_of(&fact))
        }
        "compat.nearest" => {
            let subject: VersionFact =
                serde_json::from_value(input.get("subject").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid subject: {error}"))?;
            let candidates: Vec<VersionFact> = serde_json::from_value(
                input
                    .get("candidates")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            )
            .map_err(|error| format!("invalid candidates: {error}"))?;
            value_outcome(nearest(&subject, &candidates))
        }
        "compat.gpu" => compat_repository_value(input, "gpu"),
        "compat.kubernetes" => compat_repository_value(input, "kubernetes"),
        "drift.valueAt" => value_outcome(value_at(
            input.get("document").unwrap_or(&Value::Null),
            string(input, "pointer")?,
        )),
        "drift.imageTag" => option_outcome(image_tag(
            input.get("document").unwrap_or(&Value::Null),
            string(input, "pointer")?,
        )),
        "drift.repositoryClaims" => repository_value(input, "claims"),
        "drift.command" => drift_command_value(input),
        "drift.align" => drift_align_value(input),
        "snippet.check" => snippet_check_value(input),
        "snippet.inputProblem" => option_outcome(snippet_input_problem(
            string(input, "path")?,
            string(input, "content")?,
        )),
        "snippet.runtime" => {
            let language = language_from(string(input, "language")?)?;
            let project: SnippetProjectFile =
                serde_json::from_value(input.get("project").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid project: {error}"))?;
            match snippet_target_declarations(&language, &project) {
                Ok(declarations) => value_outcome(declarations),
                Err(error) => Ok(js_error_outcome(error)),
            }
        }
        "snippet.runtimeSummary" => {
            let registry = string(input, "registry")?;
            let rule = input.get("rule").cloned().unwrap_or(Value::Null);
            let path = string(input, "path")?;
            let declarations =
                serde_json::from_value::<Vec<offing::port::snippet_runtime::TargetDeclaration>>(
                    input
                        .get("declarations")
                        .cloned()
                        .unwrap_or_else(|| json!([])),
                )
                .map_err(|error| format!("invalid declarations: {error}"))?;
            match snippet_runtime_summary(registry, &rule, path, &declarations) {
                Ok(summary) => option_outcome(summary),
                Err(error) => Ok(js_error_outcome(error)),
            }
        }
        "snippet.symbolFindings" => {
            let path = string(input, "path")?;
            let content = string(input, "content")?;
            let event = input.get("event").and_then(Value::as_str);
            let project = match input.get("project") {
                Some(value) if !value.is_null() => Some(
                    serde_json::from_value::<SnippetProjectFile>(value.clone())
                        .map_err(|error| format!("invalid project: {error}"))?,
                ),
                _ => None,
            };
            match snippet_symbol_findings(path, content, event, project.as_ref()) {
                Ok(findings) => value_outcome(findings),
                Err(error) => Ok(js_error_outcome(error)),
            }
        }
        "upgrade.validation" => upgrade_validation_value(input),
        "upgrade.plan" => upgrade_plan_value(input),
        "cli.artifactFlag" => {
            let state = json!({ "args": strings(input, "args") });
            option_outcome(artifact_flag(&state))
        }
        "cli.artifactScanProblem" => {
            let flag = string(input, "flag")?;
            let mut state = json!({
                "args": strings(input, "args"),
                "command": input.get("command").and_then(Value::as_str).unwrap_or("scan"),
                "positional": strings(input, "positional"),
            });
            let recorded_values: Vec<Value> = match input.get("values") {
                Some(Value::Array(values)) => values.clone(),
                _ => match input.get("value") {
                    Some(value) if !value.is_null() => vec![value.clone()],
                    _ => Vec::new(),
                },
            };
            let mut map = Map::new();
            map.insert(flag.to_owned(), Value::Array(recorded_values));
            state["optionValues"] = Value::Object(map);
            option_outcome(artifact_scan_problem(&state, flag))
        }
        other => Err(format!("unknown artifacts adapter op {other}")),
    }
}

#[test]
fn replays_the_typescript_artifacts_recording() {
    replay(RECORDING, artifacts_adapter).unwrap();
}

#[test]
fn artifacts_recording_outputs_validate_against_published_schemas() {
    let recording: Value = serde_json::from_str(RECORDING).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    let mut snippet_cases = 0;
    let mut sbom_file_cases = 0;
    for case in cases {
        let id = case["id"].as_str().unwrap();
        if case["expected"]["kind"] != "value" {
            continue;
        }
        let value = &case["expected"]["value"];
        if id.starts_with("snippet.check.") {
            assert_schema("check-snippet.v1.schema.json", value);
            snippet_cases += 1;
        } else if id.starts_with("sbom.file.") {
            assert_schema("scan.v1.schema.json", value);
            sbom_file_cases += 1;
        }
    }
    assert!(snippet_cases > 0);
    assert!(sbom_file_cases >= 3);
}

#[test]
fn artifact_flag_parsing_mirrors_command_runtime() {
    let state = |args: &[&str]| {
        json!({
            "args": args,
            "command": "scan",
            "positional": []
        })
    };
    assert_eq!(
        artifact_scan_problem(&state(&["scan", "--image=fixture.tar"]), "--image").unwrap(),
        "Use offing scan --image <image:ref|archive.tar> with exactly one image."
    );
    assert_eq!(
        artifact_scan_problem(&state(&["scan", "--image", ""]), "--image").unwrap(),
        "Use offing scan --image <image:ref|archive.tar> with exactly one image."
    );
    assert_eq!(
        artifact_scan_problem(&state(&["scan", "--sbom", "--demo"]), "--sbom").unwrap(),
        "Use offing scan --sbom <file|-> with exactly one SBOM."
    );
    assert!(
        artifact_scan_problem(&state(&["scan", "--sbom", "a.json", "--sbom"]), "--sbom").is_none()
    );
    assert!(
        artifact_scan_problem(&state(&["scan", "--image", "fixture.tar"]), "--image").is_none()
    );
    assert_eq!(
        artifact_scan_problem(
            &state(&["scan", "--image", "fixture.tar", "--demo"]),
            "--image"
        )
        .unwrap(),
        "--image cannot be combined with repository operands, --demo, --all, --by-owner, --package, --write-status, --interactive, --why-red, --sbom."
    );
}
