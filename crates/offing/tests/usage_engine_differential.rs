use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::differential::{Outcome, replay};
use offing::port::engine::detect::EngineDetector;
use offing::port::engine::index::{ScanOptions, scan_projects, scan_repository};
use offing::port::required::CoreResult;
use offing::types::{
    DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs,
    DetectorUnclassifiedReference, MultiScanResult, ScanResult,
};
use serde_json::{Map, Value, json};

const RECORDING: &str = include_str!("../../../rust/module-cases/usage-engine.json");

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

fn normalize_paths(value: Value, root: &str) -> Value {
    match value {
        Value::String(text) => Value::String(text.replace(root, "<root>").replace('\\', "/")),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| normalize_paths(item, root))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize_paths(item, root)))
                .collect(),
        ),
        other => other,
    }
}

fn project_result(result: &ScanResult) -> CoreResult<Value> {
    let value = serde_json::to_value(result)
        .map_err(|error| offing::port::required::JsError::error(error.to_string()))?;
    let mut object = Map::new();
    for key in [
        "schemaVersion",
        "root",
        "scannedAt",
        "findings",
        "unclassified",
        "diagnostics",
        "coverage",
    ] {
        if let Some(item) = value.get(key) {
            object.insert(key.to_owned(), item.clone());
        }
    }
    Ok(Value::Object(object))
}

fn project_multi(result: &MultiScanResult, root: &str) -> CoreResult<Value> {
    let mut projects = Vec::new();
    for project in &result.projects {
        projects.push(json!({
            "path": project.path,
            "findings": project.findings,
            "result": project_result(&project.result)?,
        }));
    }
    let value = json!({
        "schemaVersion": result.schema_version,
        "projects": projects,
        "total": result.total,
    });
    Ok(normalize_paths(normalize(value), root))
}

struct TempRoot {
    root: PathBuf,
}

impl TempRoot {
    fn new() -> Result<Self, String> {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("offing-usage-engine-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        Ok(Self { root })
    }

    fn write_files(&self, base: &std::path::Path, files: Option<&Value>) -> Result<(), String> {
        let Some(files) = files.and_then(Value::as_object) else {
            return Ok(());
        };
        for (path, contents) in files {
            let target = base.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            let contents = contents
                .as_str()
                .ok_or_else(|| "file contents must be strings".to_owned())?;
            std::fs::write(target, contents).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    fn path(&self) -> &str {
        self.root.to_str().unwrap_or("")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

struct JsonDetector {
    api_version: String,
    id: String,
    version: Option<String>,
    inputs: Option<DetectorInputs>,
    analyze_mode: bool,
    findings: Vec<DetectorFinding>,
    unclassified: Vec<DetectorUnclassifiedReference>,
}

impl JsonDetector {
    fn from_spec(spec: &Value) -> Result<Self, String> {
        let api_version = spec
            .get("apiVersion")
            .and_then(Value::as_str)
            .unwrap_or("offing.detector.v1")
            .to_owned();
        let id = spec
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| "detector id is required".to_owned())?
            .to_owned();
        let version = spec
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let inputs = spec
            .get("inputs")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| error.to_string())?;
        let findings = spec
            .get("findings")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| error.to_string())?
            .unwrap_or_default();
        let unclassified = spec
            .get("unclassified")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| error.to_string())?
            .unwrap_or_default();
        Ok(Self {
            api_version,
            id,
            version,
            inputs,
            analyze_mode: spec.get("mode").and_then(Value::as_str) == Some("analyze"),
            findings,
            unclassified,
        })
    }
}

impl EngineDetector for JsonDetector {
    fn api_version(&self) -> &str {
        &self.api_version
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }
    fn inputs(&self) -> Option<&DetectorInputs> {
        self.inputs.as_ref()
    }
    fn scan(&self, _context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        if self.analyze_mode {
            Ok(Vec::new())
        } else {
            Ok(self.findings.clone())
        }
    }
    fn analyze(&self, _context: &DetectorContext) -> Option<CoreResult<DetectorAnalysis>> {
        self.analyze_mode.then(|| {
            Ok(DetectorAnalysis {
                findings: self.findings.clone(),
                unclassified: self.unclassified.clone(),
            })
        })
    }
}

fn detectors_from(input: &Value) -> Result<Vec<JsonDetector>, String> {
    input
        .get("detectors")
        .and_then(Value::as_array)
        .ok_or_else(|| "input `detectors` must be an array".to_owned())?
        .iter()
        .map(JsonDetector::from_spec)
        .collect()
}

fn scan_options(input: &Value) -> ScanOptions<'static> {
    ScanOptions {
        no_cache: Some(
            input
                .get("noCache")
                .and_then(Value::as_bool)
                .unwrap_or(true),
        ),
        scanned_at: input
            .get("scannedAt")
            .and_then(Value::as_str)
            .map(str::to_owned),
        data_version: input
            .get("dataVersion")
            .and_then(Value::as_str)
            .map(str::to_owned),
        ..Default::default()
    }
}

fn result_outcome(result: CoreResult<Value>) -> Result<Outcome, String> {
    match result {
        Ok(value) => Ok(Outcome::Value { value }),
        Err(error) => Ok(Outcome::Error {
            name: error.name,
            message: error.message,
            code: error.code,
        }),
    }
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "input `op` must be a string".to_owned())?;
    let detectors = detectors_from(input)?;
    let detector_refs: Vec<&dyn EngineDetector> = detectors
        .iter()
        .map(|detector| detector as &dyn EngineDetector)
        .collect();
    let mut options = scan_options(input);
    match op {
        "engine.scanRepository" => {
            let tree = TempRoot::new()?;
            tree.write_files(&tree.root, input.get("files"))?;
            let result = scan_repository(tree.path(), &detector_refs, Some(&mut options)).and_then(
                |result| {
                    project_result(&result)
                        .map(|value| normalize_paths(normalize(value), tree.path()))
                },
            );
            result_outcome(result)
        }
        "engine.scanProjects" => {
            let tree = TempRoot::new()?;
            let projects = input
                .get("projects")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut paths_by_name = std::collections::HashMap::new();
            for project in &projects {
                let name = project
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "project name is required".to_owned())?;
                let path = tree.root.join(name);
                tree.write_files(&path, project.get("files"))?;
                paths_by_name.insert(name.to_owned(), path);
            }
            let order = input
                .get("order")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut paths = Vec::new();
            for name in order {
                let name = name
                    .as_str()
                    .ok_or_else(|| "project order entries must be strings".to_owned())?;
                let path = paths_by_name
                    .get(name)
                    .ok_or_else(|| format!("unknown project {name}"))?;
                paths.push(path.to_string_lossy().into_owned());
            }
            let result = scan_projects(&paths, &detector_refs, Some(&mut options))
                .and_then(|result| project_multi(&result, tree.path()));
            result_outcome(result)
        }
        other => Err(format!("unknown engine fixture op: {other}")),
    }
}

#[test]
fn replays_the_engine_gate_recording() {
    replay(RECORDING, adapter).unwrap();
    let recording: Value = serde_json::from_str(RECORDING).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 5);
}
