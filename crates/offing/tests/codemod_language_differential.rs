mod package_common;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use indexmap::IndexMap;
use offing::differential::{Outcome, replay};
use offing::port::detectors::github_actions_node::SetupRuntime;
use offing::port::detectors::python::parse_ini::IniFile;
use offing::port::fix::codemods::dockerfile_legacy;
use offing::port::fix::codemods::node_buffer;
use offing::port::fix::codemods::node_renames;
use offing::port::fix::codemods::packages;
use offing::port::fix::codemods::php_8;
use offing::port::fix::codemods::python_imp;
use offing::port::fix::codemods::python_renames;
use offing::port::fix::codemods::python_utcnow;
use offing::port::fix::codemods::shared::edits::{
    Edit, apply_edits, compose_patches, diff_for, label_patch, patch_for,
};
use offing::port::fix::codemods::shared::kubernetes_schema::{
    read_manifest, structural_api, structural_edits,
};
use offing::port::fix::codemods::shared::python_classifiers::rewrite_python_classifiers;
use offing::port::fix::codemods::shared::python_ini::rewrite_python_ini;
use offing::port::fix::codemods::shared::runner_labels::plan_runner_labels;
use offing::port::fix::codemods::shared::setup_runtime::{RuntimeTarget, setup_runtime_planner};
use offing::port::fix::codemods::shared::source::{
    inside_repository, locate, newline_reason, offset_of, relative_posix, resolve_posix,
};
use offing::port::required::{CoreResult, JsError};
use offing::port::usage::tree_sitter::{Grammar, parse_source};
use offing::types::{Finding, ScanResult, ScanResultSchemaVersion};
use serde::Serialize;
use serde_json::{Value, json};

const CORPUS: &str = include_str!("../../../rust/module-cases/codemod-language.json");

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

fn error_outcome(error: JsError) -> Result<Outcome, String> {
    Ok(Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    })
}

fn split_core<T: Serialize>(result: CoreResult<Result<T, String>>) -> Result<Outcome, String> {
    match result {
        Ok(Ok(value)) => value_outcome(value),
        Ok(Err(reason)) => value_outcome(reason),
        Err(error) => error_outcome(error),
    }
}

fn option_core<T: Serialize>(result: CoreResult<Option<T>>) -> Result<Outcome, String> {
    match result {
        Ok(Some(value)) => value_outcome(value),
        Ok(None) => Ok(Outcome::Undefined),
        Err(error) => error_outcome(error),
    }
}

fn compact_finding(finding: &Finding, reason: &str) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("id".into(), json!(finding.id));
    map.insert("ruleId".into(), json!(finding.rule_id));
    map.insert("detector".into(), json!(finding.detector));
    map.insert("title".into(), json!(finding.title));
    map.insert("summary".into(), json!(finding.summary));
    map.insert(
        "severity".into(),
        serde_json::to_value(finding.severity).unwrap_or(Value::Null),
    );
    map.insert(
        "confidence".into(),
        serde_json::to_value(finding.confidence).unwrap_or(Value::Null),
    );
    map.insert(
        "location".into(),
        serde_json::to_value(&finding.location).unwrap_or(Value::Null),
    );
    map.insert("reason".into(), json!(reason));
    Value::Object(map)
}

fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "offing-codemod-module-{label}-{}-{id}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn write_files(root: &Path, files: &Value) {
    if let Some(map) = files.as_object() {
        for (name, content) in map {
            let full = root.join(name);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(full, content.as_str().unwrap_or("")).unwrap();
        }
    }
}

fn result_for(root: &Path, input: &Value, findings: Vec<Finding>) -> ScanResult {
    ScanResult {
        schema_version: ScanResultSchemaVersion::OffingScanV1,
        root: root.to_string_lossy().into_owned(),
        scanned_at: input
            .get("scannedAt")
            .and_then(Value::as_str)
            .unwrap_or("2026-01-01T00:00:00.000Z")
            .to_owned(),
        identity: None,
        image: None,
        policy: None,
        findings,
        jobs: None,
        unclassified: None,
        diagnostics: Vec::new(),
        selection: None,
        data: None,
        suppressions: None,
        as_of: input.get("asOf").and_then(Value::as_str).map(str::to_owned),
        coverage: None,
        incompatibilities: None,
    }
}

fn parse_findings(input: &Value) -> Result<Vec<Finding>, String> {
    input
        .get("findings")
        .cloned()
        .unwrap_or_else(|| json!([]))
        .as_array()
        .cloned()
        .ok_or_else(|| "input findings must be an array".to_owned())?
        .into_iter()
        .map(|value| {
            serde_json::from_value::<Finding>(value)
                .map_err(|error| format!("bad finding: {error}"))
        })
        .collect()
}

fn edits_from(input: &Value, key: &str) -> Vec<Edit> {
    input
        .get(key)
        .cloned()
        .and_then(|value| serde_json::from_value::<Vec<Edit>>(value).ok())
        .unwrap_or_default()
}

fn plan_patches_and_refusals(input: &Value) -> Result<Outcome, String> {
    let fixer = input
        .get("fixer")
        .and_then(Value::as_str)
        .ok_or_else(|| "fixer.plan needs a fixer".to_owned())?;
    let root = temp_dir(fixer);
    write_files(&root, input.get("files").unwrap_or(&json!({})));
    let findings = parse_findings(input)?;
    let result = result_for(&root, input, findings);
    let mut refusals: Vec<Value> = Vec::new();
    let outcome = {
        let mut refuse = |finding: &Finding, reason: &str| {
            refusals.push(compact_finding(finding, reason));
        };
        match fixer {
            "dockerfile-legacy" => dockerfile_legacy::plan_with_refuse(&result, &mut refuse),
            "node-buffer" => node_buffer::plan_with_refuse(&result, &mut refuse),
            "node-renames" => node_renames::plan_with_refuse(&result, &mut refuse),
            "php-8" => php_8::plan_with_refuse(&result, &mut refuse),
            "python-imp" => python_imp::plan_with_refuse(&result, &mut refuse),
            "python-renames" => python_renames::plan_with_refuse(&result, &mut refuse),
            "python-utcnow" => python_utcnow::plan_with_refuse(&result, &mut refuse),
            other => Err(JsError::error(format!("unknown fixer {other}"))),
        }
    };
    let _ = std::fs::remove_dir_all(&root);
    match outcome {
        Ok(patches) => value_outcome(json!({ "patches": patches, "refusals": refusals })),
        Err(error) => error_outcome(error),
    }
}

struct InjectedTargets {
    targets: Value,
}

impl RuntimeTarget for InjectedTargets {
    fn target(&mut self, runtime: SetupRuntime, value: &str) -> CoreResult<Option<String>> {
        let key = match runtime {
            SetupRuntime::Node => "node",
            SetupRuntime::Python => "python",
        };
        let entry = self
            .targets
            .get(key)
            .and_then(|map| map.get(value))
            .cloned()
            .unwrap_or(Value::Null);
        Ok(entry.as_str().map(str::to_owned))
    }

    fn held(&self, runtime: SetupRuntime) -> Option<String> {
        let key = match runtime {
            SetupRuntime::Node => "node",
            SetupRuntime::Python => "python",
        };
        self.targets
            .get(key)
            .and_then(|map| map.get("held"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    }
}

fn run_op(input: &Value) -> Result<Outcome, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "input needs op".to_owned())?;
    match op {
        "edits.apply" => {
            let source = input["source"].as_str().unwrap_or("");
            let edits = edits_from(input, "edits");
            value_outcome(apply_edits(source, &edits))
        }
        "edits.diff" => {
            let patch = diff_for(
                input["path"].as_str().unwrap_or(""),
                input["before"].as_str().unwrap_or(""),
                input["after"].as_str().unwrap_or(""),
            );
            match patch {
                Some(value) => value_outcome(value),
                None => Ok(Outcome::Undefined),
            }
        }
        "edits.patch" => {
            let edits = edits_from(input, "edits");
            let patch = patch_for(
                input["path"].as_str().unwrap_or(""),
                input["before"].as_str().unwrap_or(""),
                &edits,
                input
                    .get("combine")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            );
            match patch {
                Some(value) => value_outcome(value),
                None => Ok(Outcome::Undefined),
            }
        }
        "edits.compose" => {
            let mut patches = Vec::new();
            for item in input["items"].as_array().cloned().unwrap_or_default() {
                let edits = edits_from(&item, "edits");
                let Some(patch) = patch_for(
                    item["path"].as_str().unwrap_or(""),
                    item["before"].as_str().unwrap_or(""),
                    &edits,
                    item.get("combine")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                ) else {
                    return Ok(Outcome::Undefined);
                };
                patches.push(label_patch(&patch, item["fixer"].as_str().unwrap_or("")));
            }
            value_outcome(compose_patches(&patches))
        }
        "source.resolve" => {
            let root = input["root"].as_str().unwrap_or("");
            let path = input["path"].as_str().unwrap_or("");
            let normalized = resolve_posix(root, path);
            let relative = relative_posix(root, &normalized);
            let inside = inside_repository(root, path);
            value_outcome(json!({
                "value": inside,
                "normalized": normalized,
                "relative": relative,
            }))
        }
        "source.relative-cwd" => {
            let target = resolve_posix("", input["target"].as_str().unwrap_or(""));
            value_outcome(json!({
                "value": {
                    "relative": relative_posix(input["from"].as_str().unwrap_or(""), &target),
                },
            }))
        }
        "parse.source" => {
            let grammar = Grammar::parse(input["grammar"].as_str().unwrap_or(""))
                .ok_or_else(|| "unknown grammar".to_owned())?;
            let source = input["source"].as_str().unwrap_or("");
            match parse_source(grammar, source, None).map_err(|error| error.message)? {
                Some(tree) => {
                    let root = tree.root_node();
                    value_outcome(json!({ "error": root.has_error(), "sexp": root.to_sexp() }))
                }
                None => Ok(Outcome::Undefined),
            }
        }
        "source.locate" => {
            let source = input["source"].as_str().unwrap_or("");
            let line = input["line"].as_f64().unwrap_or(0.0);
            let column = input["column"].as_f64().unwrap_or(0.0);
            let offset = input["offset"].as_u64().unwrap_or(0) as usize;
            let (located_line, located_column) = locate(source, offset);
            value_outcome(json!({
                "offset": offset_of(source, line, column),
                "located": { "line": located_line, "column": located_column },
            }))
        }
        "source.newline" => {
            let reason = newline_reason(
                input["text"].as_str().unwrap_or(""),
                input["noun"].as_str().unwrap_or("source file"),
            );
            match reason {
                Some(reason) => value_outcome(reason),
                None => Ok(Outcome::Undefined),
            }
        }
        "packages.npm" => split_core(packages::npm::npm_manifest_edit(
            input["source"].as_str().unwrap_or(""),
            input["from"].as_str().unwrap_or(""),
            input["to"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
        )),
        "packages.requirements" => split_core(packages::python::requirements_manifest_edit(
            input["source"].as_str().unwrap_or(""),
            input["from"].as_str().unwrap_or(""),
            input["to"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
        )),
        "packages.pyproject" => split_core(packages::python::pyproject_manifest_edit(
            input["source"].as_str().unwrap_or(""),
            input["from"].as_str().unwrap_or(""),
            input["to"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
        )),
        "packages.script" => split_core(packages::python::script_manifest_edit(
            input["source"].as_str().unwrap_or(""),
            input["from"].as_str().unwrap_or(""),
            input["to"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
        )),
        "packages.specifier" => split_core(packages::specifiers::specifier_edit(
            input["source"].as_str().unwrap_or(""),
            input["from"].as_str().unwrap_or(""),
            input["to"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
            input["path"].as_str().unwrap_or(""),
        )),
        "packages.npmRange" => option_core(packages::ranges::npm_range(
            input["original"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
        )),
        "packages.pythonRange" => option_core(packages::ranges::python_range(
            input["original"].as_str().unwrap_or(""),
            input["vers"].as_str().unwrap_or(""),
            input
                .get("poetry")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        )),
        "packages.standalone" => option_core(packages::index::standalone_successor(
            input.get("rule"),
            input["ecosystem"].as_str().unwrap_or(""),
        )),
        "packages.manifestSource" => {
            let root = temp_dir("manifest");
            write_files(&root, input.get("files").unwrap_or(&json!({})));
            let result = packages::index::manifest_source(
                &root.to_string_lossy(),
                input["path"].as_str().unwrap_or(""),
            );
            let _ = std::fs::remove_dir_all(&root);
            match result {
                Ok(text) => value_outcome(json!({ "text": text })),
                Err(reason) => value_outcome(json!({ "reason": reason })),
            }
        }
        "packages.planManifest" => {
            let root = temp_dir("planmanifest");
            write_files(&root, input.get("files").unwrap_or(&json!({})));
            let findings = parse_findings(input)?;
            let result = result_for(&root, input, findings);
            let npm_rules = input
                .get("npmRules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut npm_map: IndexMap<String, packages::index::PackageRename> = IndexMap::new();
            for item in input
                .get("npm")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                let id = item["id"].as_str().unwrap_or("").to_owned();
                let rename = packages::index::PackageRename {
                    from: item["from"].as_str().unwrap_or("").to_owned(),
                    to: item["to"].as_str().unwrap_or("").to_owned(),
                };
                npm_map.insert(id, rename);
            }
            let skipped: HashSet<String> = input
                .get("skippedImports")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let mut refusals: Vec<Value> = Vec::new();
            let patches = {
                let mut refuse = |finding: &Finding, reason: &str| {
                    refusals.push(compact_finding(finding, reason));
                };
                packages::index::plan_manifest_replacements(
                    &result,
                    &npm_rules,
                    &npm_map,
                    &skipped,
                    &mut refuse,
                )
            };
            let _ = std::fs::remove_dir_all(&root);
            match patches {
                Ok(patches) => value_outcome(json!({ "patches": patches, "refusals": refusals })),
                Err(error) => error_outcome(error),
            }
        }
        "packages.planCoordinates" => {
            let root = temp_dir("plancoordinates");
            write_files(&root, input.get("files").unwrap_or(&json!({})));
            let findings = parse_findings(input)?;
            let result = result_for(&root, input, findings);
            let mut refusals: Vec<Value> = Vec::new();
            let outcome = {
                let mut refuse = |finding: &Finding, reason: &str| {
                    refusals.push(compact_finding(finding, reason));
                };
                packages::coordinates::plan_coordinate_replacements(&result, &mut refuse)
            };
            let _ = std::fs::remove_dir_all(&root);
            match outcome {
                Ok(patches) => value_outcome(json!({ "patches": patches, "refusals": refusals })),
                Err(error) => error_outcome(error),
            }
        }
        "shared.kubernetesApi" => {
            let api = structural_api(
                input["from"].as_str().unwrap_or(""),
                input["kind"].as_str().unwrap_or(""),
            );
            match api {
                Some(api) => value_outcome(json!({
                    "kind": api.kind,
                    "from": api.from,
                    "to": api.to,
                })),
                None => Ok(Outcome::Undefined),
            }
        }
        "shared.kubernetes" => {
            let text = input["text"].as_str().unwrap_or("");
            let manifest = read_manifest(text);
            let api_node = &input["api"];
            let api = structural_api(
                api_node["from"].as_str().unwrap_or(""),
                api_node["kind"].as_str().unwrap_or(""),
            );
            let Some(api) = api else {
                return value_outcome(json!({ "reason": "no api" }));
            };
            let line = input["line"].as_u64().unwrap_or(0) as usize;
            match structural_edits(&manifest, line, &api) {
                Ok(edits) => value_outcome(json!({ "edits": edits })),
                Err(reason) => value_outcome(json!({ "reason": reason })),
            }
        }
        "shared.pythonIni" => {
            let name = match input["name"].as_str().unwrap_or("") {
                "setup.cfg" => IniFile::SetupCfg,
                _ => IniFile::ToxIni,
            };
            let findings = parse_findings(input)?;
            let mut refusals = Vec::new();
            let text = rewrite_python_ini(
                name,
                input["path"].as_str().unwrap_or(""),
                input["source"].as_str().unwrap_or(""),
                &findings,
                input["supported"].as_str().unwrap_or(""),
                &mut |finding, reason| refusals.push(compact_finding(finding, reason)),
            );
            value_outcome(json!({ "text": text, "refusals": refusals }))
        }
        "shared.pythonClassifiers" => {
            let findings = parse_findings(input)?;
            let mut refusals = Vec::new();
            let text = rewrite_python_classifiers(
                input["text"].as_str().unwrap_or(""),
                &findings,
                &mut |finding, reason| refusals.push(compact_finding(finding, reason)),
            );
            value_outcome(json!({ "text": text, "refusals": refusals }))
        }
        "shared.runnerLabels" => {
            let findings = parse_findings(input)?;
            let mut refusals = Vec::new();
            let result = plan_runner_labels(
                input["contents"].as_str().unwrap_or(""),
                &findings,
                &mut |finding, reason| refusals.push(compact_finding(finding, reason)),
            );
            match result {
                Ok(edits) => value_outcome(json!({ "edits": edits, "refusals": refusals })),
                Err(error) => error_outcome(error),
            }
        }
        "shared.setupRuntime" => {
            let root = temp_dir("setup");
            write_files(&root, input.get("files").unwrap_or(&json!({})));
            let findings = parse_findings(input)?;
            let result = result_for(&root, input, findings.clone());
            let planner = setup_runtime_planner(&result);
            let mut refusals = Vec::new();
            let mut targets = InjectedTargets {
                targets: input.get("targets").cloned().unwrap_or_else(|| json!({})),
            };
            let edits = planner.plan(
                input["contents"].as_str().unwrap_or(""),
                &findings,
                &mut |finding, reason| refusals.push(compact_finding(finding, reason)),
                &mut targets,
            );
            let _ = std::fs::remove_dir_all(&root);
            match edits {
                Ok(edits) => value_outcome(json!({ "edits": edits, "refusals": refusals })),
                Err(error) => error_outcome(error),
            }
        }
        "fixer.plan" => plan_patches_and_refusals(input),
        other => Err(format!("unknown op {other}")),
    }
}

#[test]
fn replays_codemod_language_module_recording() {
    replay(CORPUS, run_op).unwrap();
}
